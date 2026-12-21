//! t3code-claude-trim: a pass-through wrapper for Claude Code, set as T3 Code's
//! Claude binary path.
//!
//! T3 Code hands its extra instructions to the Agent SDK as
//! `systemPrompt.append`, and the SDK sends them to Claude Code as
//! `appendSystemPrompt` in the first stdin message, an `initialize` control
//! request. With browser or device access on, T3 also answers the `SubagentStart`
//! hook with instructions for Claude Code's own subagents. This wrapper rewrites
//! only those two texts, removing what concerns denied tools (see filter.rs).
//! Everything else passes through untouched: stdin is relayed line by line, and
//! stdout and stderr are inherited, so the wrapper never sees them.
//!
//! Any surprise (no `initialize`, a renamed field, invalid JSON) forwards the
//! original bytes unchanged, so the worst case is the full prompt.
//!
//! Denied tools come from, merged:
//! - `permissions.deny` in ~/.claude/settings.json (or $CLAUDE_CONFIG_DIR) and in
//!   the working directory's .claude/settings.json and .claude/settings.local.json,
//!   plus `disableWorkflows` (Workflow) and `disableArtifact` (Artifact*), or the
//!   newer `enableWorkflows` and `enableArtifact` set to false;
//! - `--disallowedTools` arguments the caller already passes;
//! - the `deny` option, minus the `keep` option. Its tools are also passed on as
//!   `--disallowedTools`, so the tools themselves are removed too. Groups: see
//!   t3::GROUPS. Third-party MCP servers it covers are turned off whole, with
//!   Claude Code's own settings for that (see turn_off_servers).
//!
//! Options are launch arguments, consumed here and never passed to Claude Code,
//! or T3CODE_CLAUDE_TRIM_* variables (see print_help). t3code-agy-trim takes the
//! same options from a file, because T3 Code has no launch arguments for
//! Antigravity.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Stdio};
use std::thread;

use t3code_trim::filter::{self, Policy};
use t3code_trim::sys;
use t3code_trim::t3::{self, Trim};

const NAME: &str = "t3code-claude-trim";
const ENV: &str = "T3CODE_CLAUDE_TRIM_";

/// `initialize` is the first message; stop looking for it after a few lines.
const SCAN_LINES: usize = 8;

#[derive(Default)]
struct Options {
    passthrough: Vec<OsString>,
    trim: Trim,
    target: Option<PathBuf>,
    log: Option<PathBuf>,
    disable: bool,
    preview: Option<PathBuf>,
    help: bool,
}

fn main() {
    let opts = parse_args();
    if opts.help {
        print_help();
        return;
    }
    let caller_denied = disallowed_args(&opts.passthrough);
    let mut patterns = settings_patterns();
    patterns.extend(caller_denied);
    let policy = Policy::new(filter::dedup(patterns)).with_trim(opts.trim.clone());

    if let Some(path) = opts.preview {
        preview(&policy, &path);
        return;
    }

    let mut args = opts.passthrough;
    if !opts.disable && !opts.trim.is_empty() {
        // `=` keeps the variadic flag from swallowing whatever argument follows.
        let denied = opts.trim.disallowed();
        if !denied.is_empty() {
            args.insert(0, format!("--disallowedTools={}", denied.join(",")).into());
        }
        turn_off_servers(&mut args, &opts.trim);
    }

    let target = opts.target.unwrap_or_else(default_target);

    sys::kill_children_with_me();

    let mut child = match Command::new(&target)
        .args(&args)
        .stdin(Stdio::piped())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => {
            eprintln!("{NAME}: cannot start {}: {err}", target.display());
            exit(127);
        }
    };

    let child_stdin = child.stdin.take().expect("piped stdin");
    let rewrite = (!opts.disable).then_some((policy, opts.log));
    thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(move || relay_stdin(child_stdin, rewrite))
        .expect("stdin thread");

    let code = match child.wait() {
        Ok(status) => status.code().unwrap_or(1),
        Err(_) => 1,
    };
    exit(code);
}

/// Options from T3CODE_CLAUDE_TRIM_* variables, then `--trim-*` arguments.
fn parse_args() -> Options {
    parse(env::args_os().skip(1), |name| {
        env::var(format!("{ENV}{name}"))
            .ok()
            .filter(|v| !v.is_empty())
    })
}

/// `var` reads a T3CODE_CLAUDE_TRIM_* variable by its suffix.
fn parse(args: impl Iterator<Item = OsString>, var: impl Fn(&str) -> Option<String>) -> Options {
    let mut opts = Options {
        target: var("TARGET").map(PathBuf::from),
        log: var("LOG").map(PathBuf::from),
        disable: var("DISABLE").is_some_and(|v| v == "1"),
        ..Options::default()
    };
    if let Some(v) = var("DENY") {
        opts.trim.deny(&v);
    }
    if let Some(v) = var("KEEP") {
        opts.trim.keep(&v);
    }
    let mut it = args;
    while let Some(arg) = it.next() {
        let s = arg.to_string_lossy().into_owned();
        let (name, inline) = match s.split_once('=') {
            Some((n, v)) if n.starts_with("--trim-") => (n.to_string(), Some(v.to_string())),
            _ => (s.clone(), None),
        };
        let mut value = || {
            inline
                .clone()
                .or_else(|| it.next().map(|v| v.to_string_lossy().into_owned()))
        };
        match name.as_str() {
            "--trim-deny" => {
                if let Some(v) = value() {
                    opts.trim.deny(&v);
                }
            }
            "--trim-keep" => {
                if let Some(v) = value() {
                    opts.trim.keep(&v);
                }
            }
            "--trim-target" => opts.target = value().map(PathBuf::from),
            "--trim-log" => opts.log = value().map(PathBuf::from),
            "--trim-preview" => opts.preview = value().map(PathBuf::from),
            "--trim-disable" => opts.disable = true,
            "--trim-help" => opts.help = true,
            _ => opts.passthrough.push(arg),
        }
    }
    opts
}

/// Values of `--disallowedTools` / `--disallowed-tools` already in the arguments.
fn disallowed_args(args: &[OsString]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let s = args[i].to_string_lossy();
        let name = s.split('=').next().unwrap_or_default();
        if name == "--disallowedTools" || name == "--disallowed-tools" {
            if let Some((_, v)) = s.split_once('=') {
                out.extend(split_list(v));
            } else {
                while i + 1 < args.len() && !args[i + 1].to_string_lossy().starts_with('-') {
                    i += 1;
                    out.extend(split_list(&args[i].to_string_lossy()));
                }
            }
        }
        i += 1;
    }
    out
}

/// Keeps Claude Code from starting the third-party MCP servers `trim` denies:
/// - all of them with `--strict-mcp-config`, which ignores every server but the
///   ones T3 passes, including any set up in T3 itself;
/// - all but some with `allowedMcpServers`, since that flag has no exceptions;
/// - single ones with `deniedMcpServers`.
fn turn_off_servers(args: &mut Vec<OsString>, trim: &Trim) {
    let denied = trim.denied_servers();
    let mut allowed = Vec::new();
    if trim.denies_third_party() {
        allowed = trim.kept_servers();
        if allowed.is_empty() {
            args.insert(0, "--strict-mcp-config".into());
        } else {
            allowed.push(t3::SERVER.into());
        }
    }
    let lists = [("allowedMcpServers", allowed), ("deniedMcpServers", denied)];
    if lists.iter().any(|(_, names)| !names.is_empty()) {
        extend_settings(args, &lists);
    }
}

/// Adds server names to lists in the `--settings` argument, which Claude Code
/// merges with the user's own settings. It uses only the last `--settings`, so
/// that one, as JSON or a file, is extended. One that can't be read stays as it is.
fn extend_settings(args: &mut Vec<OsString>, lists: &[(&str, Vec<String>)]) {
    const FLAG: &str = "--settings";
    let last = args.iter().rposition(|a| {
        let a = a.to_string_lossy();
        a == FLAG || a.starts_with("--settings=")
    });
    let Some(i) = last else {
        if let Some(settings) = with_servers("{}", lists) {
            args.insert(0, format!("{FLAG}={settings}").into());
        }
        return;
    };
    let arg = args[i].to_string_lossy().into_owned();
    if let Some(value) = arg.strip_prefix("--settings=") {
        if let Some(settings) = with_servers(value, lists) {
            args[i] = format!("{FLAG}={settings}").into();
        }
    } else if let Some(value) = args.get(i + 1).map(|v| v.to_string_lossy().into_owned()) {
        if let Some(settings) = with_servers(&value, lists) {
            args[i + 1] = settings.into();
        }
    }
}

/// `settings` is what `--settings` takes: a JSON object or the path to one.
fn with_servers(settings: &str, lists: &[(&str, Vec<String>)]) -> Option<String> {
    let mut json: serde_json::Value = if settings.trim_start().starts_with('{') {
        serde_json::from_str(settings).ok()?
    } else {
        serde_json::from_str(&fs::read_to_string(settings).ok()?).ok()?
    };
    for (key, names) in lists.iter().filter(|(_, names)| !names.is_empty()) {
        let list = json
            .as_object_mut()?
            .entry(*key)
            .or_insert_with(|| serde_json::json!([]))
            .as_array_mut()?;
        for name in names {
            let entry = serde_json::json!({ "serverName": name });
            if !list.contains(&entry) {
                list.push(entry);
            }
        }
    }
    serde_json::to_string(&json).ok()
}

fn split_list(v: &str) -> Vec<String> {
    v.split([',', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

/// Where Claude Code's native installer puts it.
fn default_target() -> PathBuf {
    let exe = if cfg!(windows) {
        "claude.exe"
    } else {
        "claude"
    };
    sys::home().map_or_else(
        || PathBuf::from(exe),
        |h| h.join(".local").join("bin").join(exe),
    )
}

fn print_help() {
    println!(
        "{NAME} {}: runs Claude Code without the T3 Code tools you deny and T3's instructions about them

Set it as T3 Code's Claude binary path. Options, as launch arguments (all other
arguments go to Claude Code) or {ENV}* variables:
  --trim-deny <list>     DENY       what to remove: groups, T3 tools, Claude Code's own
                                    tools, mcp__<server> or mcp__<server>__<tool>
  --trim-keep <list>     KEEP       groups, T3 tools or mcp__<server> to keep although
                                    the deny list covers them
  --trim-target <path>   TARGET     the real Claude Code (default: ~/.local/bin/claude)
  --trim-log <file>      LOG        append what each rewrite removed to this file
  --trim-disable         DISABLE=1  pass everything through unchanged
  --trim-preview <file>             print <file> as it would be filtered, then exit
  --trim-help                       show this help

Groups:",
        env!("CARGO_PKG_VERSION")
    );
    t3::print_groups();
}

fn settings_patterns() -> Vec<String> {
    let config_dir = env::var_os("CLAUDE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| sys::home().map(|h| h.join(".claude")));
    let mut files = Vec::new();
    if let Some(dir) = config_dir {
        files.push(dir.join("settings.json"));
    }
    if let Ok(cwd) = env::current_dir() {
        files.push(cwd.join(".claude").join("settings.json"));
        files.push(cwd.join(".claude").join("settings.local.json"));
    }
    let mut out = Vec::new();
    for file in files {
        read_settings(&file, &mut out);
    }
    out
}

fn read_settings(path: &Path, out: &mut Vec<String>) {
    let Ok(text) = fs::read_to_string(path) else {
        return;
    };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) else {
        return;
    };
    if let Some(deny) = json.pointer("/permissions/deny").and_then(|d| d.as_array()) {
        out.extend(deny.iter().filter_map(|v| v.as_str()).map(String::from));
    }
    let is = |key: &str, value: bool| json.get(key).and_then(|v| v.as_bool()) == Some(value);
    if is("disableWorkflows", true) || is("enableWorkflows", false) {
        out.push("Workflow".into());
    }
    if is("disableArtifact", true) || is("enableArtifact", false) {
        out.push("Artifact*".into());
    }
}

fn preview(policy: &Policy, path: &Path) {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(err) => {
            eprintln!("{NAME}: cannot read {}: {err}", path.display());
            exit(2);
        }
    };
    let (out, dropped) = filter::filter(policy, &text);
    print!("{out}");
    eprintln!(
        "\n--- {} -> {} bytes; removed {}:",
        text.len(),
        out.len(),
        dropped.len()
    );
    for d in dropped {
        eprintln!("  - {d}");
    }
}

/// Relays stdin to the child line by line, rewriting T3's two texts.
fn relay_stdin(mut out: std::process::ChildStdin, rewrite: Option<(Policy, Option<PathBuf>)>) {
    let stdin = io::stdin();
    let mut reader = BufReader::with_capacity(64 * 1024, stdin.lock());
    let mut line = Vec::new();
    let mut count = 0;
    // Returning drops `out`, which is EOF to the child.
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        count += 1;
        let rewritten = rewrite.as_ref().and_then(|(policy, log)| {
            let log = log.as_deref();
            let initialize = (count <= SCAN_LINES)
                .then(|| rewrite_initialize(policy, log, &line))
                .flatten();
            initialize.or_else(|| rewrite_subagent_start(policy, log, &line))
        });
        let bytes = rewritten.as_deref().unwrap_or(&line);
        if out.write_all(bytes).and_then(|_| out.flush()).is_err() {
            return;
        }
    }
}

fn contains(line: &[u8], needle: &[u8]) -> bool {
    line.windows(needle.len()).any(|w| w == needle)
}

/// Returns the rewritten line when `line` is the `initialize` control request
/// and T3's instructions in it have something to remove.
fn rewrite_initialize(policy: &Policy, log: Option<&Path>, line: &[u8]) -> Option<Vec<u8>> {
    if !contains(line, b"\"initialize\"") {
        return None;
    }
    let mut msg: serde_json::Value = serde_json::from_slice(line).ok()?;
    let request = msg.get_mut("request")?;
    if request.get("subtype")?.as_str()? != "initialize" {
        return None;
    }
    let append = request.get("appendSystemPrompt")?.as_str()?;
    let (trimmed, dropped) = filter::filter(policy, append);
    if dropped.is_empty() {
        return None;
    }
    sys::log_removed(
        log,
        "appendSystemPrompt",
        append.len(),
        trimmed.len(),
        &dropped,
    );
    request["appendSystemPrompt"] = serde_json::Value::String(trimmed);
    sys::json_line(&msg, line)
}

/// Returns the rewritten line when `line` is T3's answer to the `SubagentStart`
/// hook, whose text goes to one of Claude Code's own subagents.
fn rewrite_subagent_start(policy: &Policy, log: Option<&Path>, line: &[u8]) -> Option<Vec<u8>> {
    // The answer is short; skip the search in long lines such as pasted images.
    if line.len() > 256 * 1024 || !contains(line, b"\"SubagentStart\"") {
        return None;
    }
    let mut msg: serde_json::Value = serde_json::from_slice(line).ok()?;
    if msg.get("type")?.as_str()? != "control_response" {
        return None;
    }
    let output = msg
        .pointer_mut("/response/response/hookSpecificOutput")?
        .as_object_mut()?;
    if output.get("hookEventName")?.as_str()? != "SubagentStart" {
        return None;
    }
    let text = output.get("additionalContext")?.as_str()?;
    let (trimmed, dropped) = filter::filter(policy, text);
    if dropped.is_empty() {
        return None;
    }
    sys::log_removed(log, "SubagentStart", text.len(), trimmed.len(), &dropped);
    if trimmed.trim().is_empty() {
        output.remove("additionalContext");
    } else {
        output.insert("additionalContext".into(), trimmed.into());
    }
    sys::json_line(&msg, line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_strs(args: &[&str], var: impl Fn(&str) -> Option<String>) -> Options {
        parse(args.iter().map(OsString::from), var)
    }

    #[test]
    fn trim_options_are_consumed_and_the_rest_passed_on() {
        let o = parse_strs(
            &[
                "--trim-deny",
                "devices,link_issue",
                "--trim-keep=device_list",
                "--model",
                "x",
                "--trim-log=/l",
                "--trim-target",
                "/c",
                "--disallowedTools=Agent",
            ],
            |_| None,
        );
        assert_eq!(
            o.trim.deny,
            ["mcp__t3-code__device_*", "mcp__t3-code__link_issue"]
        );
        assert_eq!(o.trim.keep, ["mcp__t3-code__device_list"]);
        assert_eq!(o.log, Some(PathBuf::from("/l")));
        assert_eq!(o.target, Some(PathBuf::from("/c")));
        assert_eq!(o.passthrough, ["--model", "x", "--disallowedTools=Agent"]);
        assert!(!o.disable && !o.help && o.preview.is_none());
    }

    #[test]
    fn variables_come_first_and_arguments_add_or_override() {
        let o = parse_strs(
            &["--trim-deny=issues", "--trim-target", "/arg"],
            |name| match name {
                "DENY" => Some("devices".into()),
                "KEEP" => Some("ci_logs".into()),
                "TARGET" => Some("/var".into()),
                "DISABLE" => Some("1".into()),
                _ => None,
            },
        );
        assert_eq!(
            o.trim.deny,
            ["mcp__t3-code__device_*", "mcp__t3-code__*issue*"]
        );
        assert_eq!(o.trim.keep, ["mcp__t3-code__ci_logs"]);
        assert_eq!(o.target, Some(PathBuf::from("/arg")));
        assert!(o.disable);
    }

    #[test]
    fn disallowed_tools_in_both_forms() {
        let args: Vec<OsString> = [
            "--disallowedTools",
            "A",
            "B,C",
            "-p",
            "--disallowed-tools=D",
        ]
        .map(OsString::from)
        .to_vec();
        assert_eq!(disallowed_args(&args), ["A", "B", "C", "D"]);
    }

    fn turned_off(deny: &str, keep: &str, args: &[&str]) -> Vec<String> {
        let mut trim = Trim::default();
        trim.deny(deny);
        trim.keep(keep);
        let mut args: Vec<OsString> = args.iter().map(OsString::from).collect();
        turn_off_servers(&mut args, &trim);
        args.iter()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    fn json(s: &str) -> serde_json::Value {
        serde_json::from_str(s).unwrap()
    }

    #[test]
    fn third_party_servers_are_turned_off() {
        let t3_args = ["--settings", r#"{"fastMode":false}"#, "-p"];
        assert_eq!(turned_off("t3", "", &t3_args), t3_args);

        let out = turned_off("t3,third-party", "html", &t3_args);
        assert_eq!(out[0], "--strict-mcp-config");
        assert_eq!(out[1..], t3_args);

        let out = turned_off("t3,third-party", "html,mcp__a", &t3_args);
        assert_eq!((out[0].as_str(), out[2].as_str()), ("--settings", "-p"));
        assert_eq!(
            json(&out[1]),
            serde_json::json!({ "fastMode": false, "allowedMcpServers": [
                { "serverName": "a" }, { "serverName": "t3-code" }
            ] })
        );
    }

    #[test]
    fn denied_servers_join_the_settings() {
        let run = |args: &[&str]| turned_off("mcp__a,mcp__b", "", args);
        let names = serde_json::json!([{ "serverName": "a" }, { "serverName": "b" }]);

        // The last one counts, and a name that is there already isn't repeated.
        let given = r#"--settings={"deniedMcpServers":[{"serverName":"a"}]}"#;
        let out = run(&["--settings", "{}", given]);
        assert_eq!(out[..2], ["--settings", "{}"]);
        let value = out[2].strip_prefix("--settings=").unwrap();
        assert_eq!(json(value)["deniedMcpServers"], names);

        let out = run(&["-p"]);
        let value = out[0].strip_prefix("--settings=").unwrap();
        assert_eq!(json(value)["deniedMcpServers"], names);
        assert_eq!(out[1], "-p");

        // Settings that can't be read are left alone.
        assert_eq!(run(&["--settings", "{broken"]), ["--settings", "{broken"]);
        assert_eq!(run(&["--settings"]), ["--settings"]);
    }

    /// T3's browser section, as it answers the hook with.
    const BROWSER: &str = "## T3 Code browser\n\nWhen browser work was asked, `preview_*` is the browser you share with the user: `preview_status` first, then `preview_open` if no tab can be automated.";

    fn hook_answer(text: &str) -> Vec<u8> {
        let msg = serde_json::json!({
            "type": "control_response",
            "response": { "subtype": "success", "request_id": "r", "response": {
                "hookSpecificOutput": { "hookEventName": "SubagentStart", "additionalContext": text }
            } }
        });
        let mut line = serde_json::to_vec(&msg).unwrap();
        line.push(b'\n');
        line
    }

    fn policy(deny: &str) -> Policy {
        let mut trim = Trim::default();
        trim.deny(deny);
        trim.policy()
    }

    #[test]
    fn subagent_instructions_are_filtered() {
        let context = |line: &[u8]| {
            let msg: serde_json::Value = serde_json::from_slice(line).unwrap();
            msg.pointer("/response/response/hookSpecificOutput/additionalContext")
                .and_then(|v| v.as_str().map(String::from))
        };
        let out = rewrite_subagent_start(&policy("preview"), None, &hook_answer(BROWSER)).unwrap();
        assert!(out.ends_with(b"}\n"));
        assert_eq!(context(&out), None);

        let both = format!("{BROWSER}\n\nUse `html_render` for charts.");
        let out = rewrite_subagent_start(&policy("preview"), None, &hook_answer(&both)).unwrap();
        let left = context(&out).unwrap();
        assert!(left.contains("`html_render`") && !left.contains("preview_"));

        assert!(rewrite_subagent_start(&policy("theme"), None, &hook_answer(BROWSER)).is_none());
    }

    #[test]
    fn only_t3_texts_are_rewritten() {
        let p = policy("t3");
        let user = b"{\"type\":\"user\",\"message\":\"\\\"SubagentStart\\\" preview_open\"}\n";
        assert!(rewrite_subagent_start(&p, None, user).is_none());
        assert!(rewrite_initialize(&p, None, user).is_none());
        let init = serde_json::json!({
            "type": "control_request", "request_id": "1",
            "request": { "subtype": "initialize", "appendSystemPrompt": BROWSER, "hooks": null }
        });
        let mut line = serde_json::to_vec(&init).unwrap();
        line.push(b'\n');
        let out: serde_json::Value =
            serde_json::from_slice(&rewrite_initialize(&p, None, &line).unwrap()).unwrap();
        assert_eq!(
            out["request"]["appendSystemPrompt"]
                .as_str()
                .unwrap()
                .trim(),
            ""
        );
        assert!(out["request"]["hooks"].is_null());
    }
}
