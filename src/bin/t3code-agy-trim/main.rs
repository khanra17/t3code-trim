//! t3code-agy-trim: a pass-through wrapper for Antigravity's `agy`, set as T3
//! Code's Antigravity binary path. T3 Code runs a custom binary only if it is
//! named `agy` or `antigravity`, so this wrapper's executable is `agy`.
//!
//! T3 Code starts `agy acp --gemini-dir <profile> --app-data-dir antigravity-acp`
//! and has no launch arguments for Antigravity, so the options that
//! t3code-claude-trim takes as `--trim-*` arguments come from
//! `t3code-agy-trim.json` next to this executable and T3CODE_AGY_TRIM_*
//! variables (config.rs).
//!
//! For `agy acp` it:
//! - filters T3's `<t3_code_instructions>` block in each `session/prompt` and
//!   T3's system prompt append with the shared filter (acp.rs);
//! - runs T3's `t3-code` MCP server through itself to hide denied tools (mcp.rs);
//! - with `agent` set, adds `--agent <name>` and prepares T3's private profile so
//!   that agent is found and still reaches T3's tools (profile.rs).
//!
//! Every other subcommand (`usage`, `models`, ...) and every other byte passes
//! through unchanged, and stdout and stderr are inherited.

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

pub const NAME: &str = "t3code-agy-trim";
pub const ENV: &str = "T3CODE_AGY_TRIM_";

fn main() {
    let mut args: Vec<OsString> = env::args_os().skip(1).collect();
    match args.first().and_then(|a| a.to_str()) {
        Some(mcp::FLAG) => mcp::main(args.split_off(1)),
        Some("--trim-help") => return print_help(),
        Some("--trim-preview") => return preview(args.get(1).map(PathBuf::from)),
        _ => {}
    }

    let config = config::load();
    let is_acp = args.first().is_some_and(|a| a == "acp");
    let mut rewriter = None;

    if is_acp && !config.disable {
        let gemini_dir = profile::flag_value(&args, "--gemini-dir").map(PathBuf::from);
        // T3's private profile otherwise has none of your agents, for the agent
        // set here or as subagents of the built-in agent.
        if let (true, Some(dir)) = (config.link_agents, &gemini_dir) {
            profile::link_agents(dir);
        }
        let mut r = Rewriter::new(config.trim.clone());
        let mut agent_mode = false;
        if let Some(agent) = config.agent.as_ref().filter(|_| !has_agent_flag(&args)) {
            args.push("--agent".into());
            args.push(agent.into());
            agent_mode = true;
        }
        // Custom agents ignore MCP servers passed over ACP, so T3's server goes in
        // the profile's mcp_config.json instead. Only inside T3, which sets the
        // variables the bridge needs. That file is also where third-party servers
        // are turned off.
        let bridge =
            agent_mode && config.t3_mcp_in_agent && env::var_os("T3_ACP_MCP_NODE").is_some();
        let trim = &config.trim;
        let third_party = trim.denies_third_party()
            || !trim.denied_servers().is_empty()
            || !trim.denied_server_tools().is_empty();
        if let Some(dir) = gemini_dir.as_ref().filter(|_| bridge || third_party) {
            r.t3_server_in_profile = profile::write_mcp_config(dir, bridge, trim) && bridge;
        }
        if agent_mode || !config.trim.is_empty() {
            r.log = config.log.clone();
            rewriter = Some(r);
        }
    }
    // Like the launch arguments t3code-claude-trim passes on, these apply even
    // with `disable`, so stock T3 can be captured through the same wrapper.
    if is_acp {
        args.extend(config.acp_args.iter().map(OsString::from));
    }

    let target = config
        .target
        .clone()
        .or_else(profile::path_agy)
        .or_else(profile::t3_managed_agy)
        .unwrap_or_else(|| {
            eprintln!("{NAME}: no agy found; set \"target\" in {NAME}.json");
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
            eprintln!("{NAME}: cannot start {}: {err}", target.display());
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
fn relay_stdin(mut out: std::process::ChildStdin, rewriter: Rewriter) {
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
        "{NAME} {}: runs Antigravity's agy without the T3 Code tools you deny and T3's instructions about them, optionally with your custom agent

Set this agy as T3 Code's Antigravity binary path. Options, as keys in {NAME}.json
next to it or {ENV}* variables:
  deny           DENY       what to remove: groups, T3 tools, mcp__<server> or
                            mcp__<server>__<tool>
  keep           KEEP       groups, T3 tools or mcp__<server> to keep although the deny
                            list covers them
  target         TARGET     the real agy (default: agy on PATH, else T3 Code's managed runtime)
  log            LOG        append what each rewrite removed to this file
  disable        DISABLE=1  pass everything through unchanged, but still add acpArgs
  agent          AGENT      custom agent for `agy acp`, from ~/.gemini/config/agents
  linkAgents     link the T3 profile's config/agents to ~/.gemini/config/agents (default true)
  t3McpInAgent   with an agent, serve T3's tools from the profile's mcp_config.json (default true)
  acpArgs        extra arguments for `agy acp`, such as --cloud_code_endpoint for a capture
{ENV}CONFIG names another options file. The first five are t3code-claude-trim's --trim-* options.

  --trim-preview <file>  print a captured <t3_code_instructions> block as it would be filtered, then exit
  --trim-help            show this help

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
    let r = Rewriter::new(config::load().trim);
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
