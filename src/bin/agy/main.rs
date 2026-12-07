//! `agy`: a pass-through wrapper for Antigravity's `agy`, set as T3 Code's
//! Antigravity binary path. T3 Code only accepts a custom binary named `agy` or
//! `antigravity`, so it builds as `agy`.
//!
//! T3 Code starts `agy acp --gemini-dir <profile> --app-data-dir antigravity-acp`
//! and has no launch-arguments setting for Antigravity, so options come from
//! `agy-trim.json` next to this executable and $AGYTRIM_* variables (config.rs).
//!
//! For `agy acp` it:
//! - filters T3's `<t3_code_instructions>` block in each `session/prompt` and
//!   T3's system prompt append with the shared filter (acp.rs);
//! - runs T3's `t3-code` MCP server through itself to hide denied tools (mcp.rs);
//! - with `agent` set, adds `--agent <name>` and prepares T3's private profile so
//!   that agent is found and still reaches T3's tools (profile.rs).
//!
//! Every other subcommand (`usage`, `models`, ...) and every other byte passes
//! through unchanged, and stdout and stderr are inherited. $AGYTRIM_DISABLE=1
//! turns everything off.

mod acp;
mod config;
mod mcp;
mod profile;

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{exit, Command, Stdio};
use std::thread;

use t3code_trim::{sys, t3};

use acp::Rewriter;
use config::Config;

fn main() {
    let mut args: Vec<OsString> = env::args_os().skip(1).collect();
    match args.first().and_then(|a| a.to_str()) {
        Some(mcp::FLAG) => mcp::main(args.split_off(1)),
        Some("--trim-help") => return print_help(),
        Some("--trim-preview") => return preview(args.get(1).map(PathBuf::from)),
        _ => {}
    }

    let disabled = env::var_os("AGYTRIM_DISABLE").is_some_and(|v| v == "1");
    let config = if disabled {
        Config::default()
    } else {
        config::load()
    };
    let is_acp = args.first().is_some_and(|a| a == "acp");
    let mut rewriter = None;

    if is_acp && !disabled {
        let gemini_dir = profile::flag_value(&args, "--gemini-dir").map(PathBuf::from);
        // T3's private profile otherwise has none of your agents, for the agent
        // set here or as subagents of the stock agent.
        if let (true, Some(dir)) = (config.link_agents, &gemini_dir) {
            profile::link_agents(dir);
        }
        let mut r = Rewriter::new(config.deny.clone());
        let mut agent_mode = false;
        if let Some(agent) = config.agent.as_ref().filter(|_| !has_agent_flag(&args)) {
            args.push("--agent".into());
            args.push(agent.into());
            // Custom agents ignore MCP servers passed over ACP, so T3's server goes
            // in the profile's mcp_config.json instead. Only inside T3, which sets
            // the variables the bridge needs.
            if config.t3_mcp && env::var_os("T3_ACP_MCP_NODE").is_some() {
                if let Some(dir) = &gemini_dir {
                    r.t3_server_in_profile = profile::write_mcp_config(dir);
                }
            }
            r.workspace_hint = config.workspace_hint;
            agent_mode = true;
        }
        args.extend(config.acp_args.iter().map(OsString::from));
        if agent_mode || !config.deny.is_empty() {
            r.log = config.log.clone();
            rewriter = Some(r);
        }
    }

    let target = config
        .target
        .clone()
        .or_else(profile::t3_managed_agy)
        .unwrap_or_else(|| {
            eprintln!("agy (t3code-trim): no agy found; set \"target\" in agy-trim.json");
            exit(127);
        });

    sys::kill_children_with_me();

    let mut child = match Command::new(&target)
        .args(&args)
        .stdin(if rewriter.is_some() {
            Stdio::piped()
        } else {
            Stdio::inherit()
        })
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => {
            eprintln!(
                "agy (t3code-trim): cannot start {}: {err}",
                target.display()
            );
            exit(127);
        }
    };

    if let (Some(child_stdin), Some(r)) = (child.stdin.take(), rewriter) {
        thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(move || relay_stdin(child_stdin, r))
            .expect("stdin thread");
    }

    let code = match child.wait() {
        Ok(status) => status.code().unwrap_or(1),
        Err(_) => 1,
    };
    exit(code);
}

fn has_agent_flag(args: &[OsString]) -> bool {
    args.iter().any(|a| {
        let s = a.to_string_lossy();
        s == "--agent" || s.starts_with("--agent=")
    })
}

/// Relays stdin to agy line by line, rewriting T3's session and prompt requests.
fn relay_stdin(mut out: std::process::ChildStdin, mut rewriter: Rewriter) {
    let stdin = io::stdin();
    let mut reader = BufReader::with_capacity(64 * 1024, stdin.lock());
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let rewritten = rewriter.rewrite(&line);
        let bytes = rewritten.as_deref().unwrap_or(&line);
        if out.write_all(bytes).and_then(|_| out.flush()).is_err() {
            return;
        }
    }
}

fn print_help() {
    println!(
        "agy (t3code-trim {}): runs Antigravity's agy for T3 Code with your custom agent and without the T3 tools you deny

Set this agy as T3 Code's Antigravity binary path. Options, in agy-trim.json next to it:
  agent          custom agent for `agy acp`, from ~/.gemini/config/agents
  trimDeny       groups, T3 tool names or patterns to remove (as in t3code-claude-trim --trim-deny)
  target         the real agy (default: T3 Code's managed Antigravity runtime)
  linkAgents     link the T3 profile's config/agents to ~/.gemini/config/agents (default true)
  t3McpInAgent   with an agent, serve T3's tools from the profile's mcp_config.json (default true)
  workspaceHint  with an agent, add <workspace> to a new session's first prompt (default false)
  acpArgs        extra arguments for `agy acp`
  log            file to append what each rewrite removed to
Environment: AGYTRIM_CONFIG, AGYTRIM_AGENT, AGYTRIM_DENY, AGYTRIM_TARGET, AGYTRIM_LOG, AGYTRIM_DISABLE=1

  --trim-preview <file>  print a captured <t3_code_instructions> block as it would be sent

Groups:",
        env!("CARGO_PKG_VERSION")
    );
    t3::print_groups();
}

/// Prints a captured `<t3_code_instructions>` block as it would be sent, and what was removed.
fn preview(path: Option<PathBuf>) {
    let Some(text) = path.and_then(|p| fs::read_to_string(p).ok()) else {
        eprintln!("usage: agy --trim-preview <file>");
        exit(2);
    };
    let r = Rewriter::new(config::load().deny);
    let mut removed = Vec::new();
    let out = r.instructions(&text, &mut removed);
    print!("{out}");
    eprintln!(
        "\n--- {} -> {} bytes; removed {}:",
        text.len(),
        out.len(),
        removed.len()
    );
    for d in removed {
        eprintln!("  - {d}");
    }
}

/// Reads a JSON file, or None.
fn read_json(path: &Path) -> Option<serde_json::Value> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}
