//! t3code-claude-trim: a pass-through wrapper for Claude Code, set as T3 Code's
//! Claude binary path.
//!
//! T3 Code hands its extra instructions to the Agent SDK as
//! `systemPrompt.append`, and the SDK sends them to Claude Code as
//! `appendSystemPrompt` in the first stdin message, an `initialize` control
//! request. This wrapper rewrites only that field, removing what concerns
//! denied tools (see filter.rs). Everything else passes through untouched:
//! - stdout and stderr are inherited, so the wrapper never sees them;
//! - stdin is relayed line by line until `initialize` has passed, then copied raw.
//!
//! Any surprise (no `initialize`, a renamed field, invalid JSON) forwards the
//! original bytes unchanged, so the worst case is the full prompt.
//!
//! Denied tools come from, merged:
//! - `permissions.deny` in ~/.claude/settings.json (or $CLAUDE_CONFIG_DIR) and in
//!   the working directory's .claude/settings.json and .claude/settings.local.json,
//!   plus `disableWorkflows` (Workflow) and `disableArtifact` (Artifact*);
//! - `--disallowedTools` arguments the caller already passes;
//! - the `deny` option. Its tools are also passed on as `--disallowedTools`, so
//!   the tools themselves are removed too. Groups: see t3::GROUPS.
//!
//! Options are launch arguments, consumed here and never passed to Claude Code,
//! or T3CODE_CLAUDE_TRIM_* variables (see print_help). t3code-agy-trim takes the
//! same options from a file, because T3 Code has no launch arguments for
//! Antigravity.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Stdio};
use std::thread;

use t3code_trim::filter::{self, Policy};
use t3code_trim::{sys, t3};

const NAME: &str = "t3code-claude-trim";
const ENV: &str = "T3CODE_CLAUDE_TRIM_";

/// `initialize` is the first message; stop looking after a few lines.
const SCAN_LINES: usize = 8;

#[derive(Default)]
struct Options {
    passthrough: Vec<OsString>,
    deny: Vec<String>,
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
    patterns.extend(opts.deny.iter().cloned());
    let policy = Policy::new(filter::dedup(patterns));

    if let Some(path) = opts.preview {
        preview(&policy, &path);
        return;
    }

    let mut args = opts.passthrough;
    if !opts.disable && !opts.deny.is_empty() {
        // `=` keeps the variadic flag from swallowing whatever argument follows.
        let mut flag = OsString::from("--disallowedTools=");
        flag.push(opts.deny.join(","));
        args.insert(0, flag);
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
        t3::expand_deny(&v, &mut opts.deny);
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
                    t3::expand_deny(&v, &mut opts.deny);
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
    opts.deny = filter::dedup(std::mem::take(&mut opts.deny));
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
  --trim-deny <list>     DENY       groups, T3 tool names or deny patterns to remove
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
    if json.get("disableWorkflows").and_then(|v| v.as_bool()) == Some(true) {
        out.push("Workflow".into());
    }
    if json.get("disableArtifact").and_then(|v| v.as_bool()) == Some(true) {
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

/// Relays stdin to the child. Lines are inspected only until `initialize` has
/// passed; after that it is a plain byte copy.
fn relay_stdin(mut out: std::process::ChildStdin, rewrite: Option<(Policy, Option<PathBuf>)>) {
    let stdin = io::stdin();
    let mut reader = BufReader::with_capacity(64 * 1024, stdin.lock());
    if let Some((policy, log)) = rewrite {
        let mut line = Vec::new();
        for _ in 0..SCAN_LINES {
            line.clear();
            match reader.read_until(b'\n', &mut line) {
                Ok(0) | Err(_) => return,
                Ok(_) => {}
            }
            let (bytes, done) = match rewrite_initialize(&policy, log.as_deref(), &line) {
                Some(new_line) => (new_line, true),
                None => (std::mem::take(&mut line), false),
            };
            if out.write_all(&bytes).and_then(|_| out.flush()).is_err() {
                return;
            }
            if done {
                break;
            }
        }
    }
    // Raw copy for the rest of the session; drops `out` (EOF to the child) at the end.
    let mut buf = [0u8; 16 * 1024];
    loop {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => return,
            Ok(n) => {
                if out.write_all(&buf[..n]).and_then(|_| out.flush()).is_err() {
                    return;
                }
            }
        }
    }
}

/// Returns the rewritten line when `line` is the `initialize` control request.
/// A request with nothing to remove is returned as is, so the scan still stops.
fn rewrite_initialize(policy: &Policy, log: Option<&Path>, line: &[u8]) -> Option<Vec<u8>> {
    if !line.windows(12).any(|w| w == b"\"initialize\"") {
        return None;
    }
    let mut msg: serde_json::Value = serde_json::from_slice(line).ok()?;
    let request = msg.get_mut("request")?;
    if request.get("subtype")?.as_str()? != "initialize" {
        return None;
    }
    let Some(append) = request.get("appendSystemPrompt").and_then(|v| v.as_str()) else {
        return Some(line.to_vec());
    };
    let (trimmed, dropped) = filter::filter(policy, append);
    if dropped.is_empty() {
        return Some(line.to_vec());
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
                "ci,link_issue",
                "--model",
                "x",
                "--trim-log=/l",
                "--trim-target",
                "/c",
                "--disallowedTools=Agent",
            ],
            |_| None,
        );
        assert_eq!(o.deny, ["mcp__t3-code__ci_*", "mcp__t3-code__link_issue"]);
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
                "DENY" => Some("ci".into()),
                "TARGET" => Some("/var".into()),
                "DISABLE" => Some("1".into()),
                _ => None,
            },
        );
        assert_eq!(o.deny, ["mcp__t3-code__ci_*", "mcp__t3-code__*issue*"]);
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
}
