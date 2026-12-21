//! MCP filter mode: `agy --trim-mcp <command> [args...]`, or
//! `agy --trim-mcp --t3-bridge` from the profile's mcp_config.json.
//!
//! The wrapper puts itself in front of T3's `t3-code` MCP server (a stdio bridge)
//! and relays newline-delimited JSON-RPC both ways, changing only:
//! - `tools/list` results: denied tools are removed, and the tool descriptions
//!   go through the instruction filter, which drops sentences naming denied
//!   tools, such as `tool_search`'s list of T3 tool families;
//! - `tools/call` results of `tool_search`: denied tools are removed;
//! - `tools/call` requests for a denied tool, directly or through `tool_call`:
//!   answered here with an error instead of reaching T3.

use std::collections::HashMap;
use std::env;
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{exit, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

use serde_json::{json, Value};
use t3code_trim::filter::{self, Policy};
use t3code_trim::sys;
use t3code_trim::t3::{self, Trim};

use crate::{acp, config, NAME};

pub const FLAG: &str = "--trim-mcp";
pub const BRIDGE_FLAG: &str = "--t3-bridge";
/// Deny and keep patterns for the filter, comma-separated, set by the wrapper in
/// the server's environment when it rewrites T3's server entry.
pub const DENY_ENV: &str = "T3CODE_AGY_TRIM_MCP_DENY";
pub const KEEP_ENV: &str = "T3CODE_AGY_TRIM_MCP_KEEP";

#[derive(Clone, Copy)]
enum Pending {
    List,
    Search,
}

/// Entry point for MCP filter mode; `args` follow FLAG.
pub fn main(args: Vec<OsString>) -> ! {
    if args.first().is_some_and(|a| a == BRIDGE_FLAG) {
        bridge();
    }
    let mut trim = Trim::default();
    trim.deny(&env::var(DENY_ENV).unwrap_or_default());
    trim.keep(&env::var(KEEP_ENV).unwrap_or_default());
    let mut args = args.into_iter();
    let Some(command) = args.next() else {
        eprintln!("{NAME}: {FLAG} needs a command");
        exit(2);
    };
    run(command, args.collect(), Vec::new(), trim);
}

/// The server in the profile's mcp_config.json: starts T3's ACP MCP bridge from
/// the environment T3 gave this thread's agy, filtered by t3code-agy-trim.json.
fn bridge() -> ! {
    let Some(node) = env::var_os("T3_ACP_MCP_NODE") else {
        eprintln!("{NAME}: T3_ACP_MCP_NODE is not set; this server only works inside T3 Code");
        exit(2);
    };
    let mut args: Vec<OsString> = env::var_os("T3_ACP_MCP_ENTRYPOINT").into_iter().collect();
    args.push("acp-mcp-bridge".into());
    let env = vec![
        ("ELECTRON_RUN_AS_NODE".to_string(), "1".to_string()),
        (
            "T3_ACP_MCP_TOOL_EXPOSURE".to_string(),
            "deferred-proxy".to_string(),
        ),
    ];
    let trim = acp::Rewriter::new(config::load().trim).mcp_trim().clone();
    run(node, args, env, trim);
}

fn run(command: OsString, args: Vec<OsString>, extra_env: Vec<(String, String)>, trim: Trim) -> ! {
    let policy = Arc::new(trim.policy());

    sys::kill_children_with_me();

    let mut child = match Command::new(&command)
        .args(&args)
        .env_remove(DENY_ENV)
        .env_remove(KEEP_ENV)
        .envs(extra_env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
    {
        Ok(child) => child,
        Err(err) => {
            eprintln!(
                "{NAME}: cannot start MCP server {}: {err}",
                command.to_string_lossy()
            );
            exit(127);
        }
    };
    let out = Arc::new(Mutex::new(io::stdout()));
    let pending: Arc<Mutex<HashMap<String, Pending>>> = Arc::default();

    let mut child_in = child.stdin.take().expect("piped stdin");
    {
        let (policy, out, pending) = (policy.clone(), out.clone(), pending.clone());
        thread::spawn(move || {
            for_each_line(io::stdin().lock(), |line| {
                match inbound(&policy, &pending, line) {
                    Inbound::Forward => child_in
                        .write_all(line)
                        .and_then(|_| child_in.flush())
                        .is_ok(),
                    Inbound::Answer(reply) => write_line(&out, &reply),
                }
            });
        });
    }
    let child_out = child.stdout.take().expect("piped stdout");
    thread::spawn(move || {
        for_each_line(BufReader::new(child_out), |line| {
            let rewritten = outbound(&policy, &pending, line);
            write_line(&out, rewritten.as_deref().unwrap_or(line))
        });
    });
    let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(1);
    exit(code);
}

fn for_each_line(mut reader: impl BufRead, mut f: impl FnMut(&[u8]) -> bool) {
    let mut line = Vec::new();
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        if !f(&line) {
            return;
        }
    }
}

fn write_line(out: &Mutex<io::Stdout>, bytes: &[u8]) -> bool {
    let Ok(out) = out.lock() else {
        return false;
    };
    let mut lock = out.lock();
    let mut ok = lock.write_all(bytes).is_ok();
    if !bytes.ends_with(b"\n") {
        ok &= lock.write_all(b"\n").is_ok();
    }
    ok && lock.flush().is_ok()
}

fn denied(policy: &Policy, tool: &str) -> bool {
    policy.is_denied(&format!("{}{tool}", t3::PREFIX))
}

fn without_denied(policy: &Policy, tools: &mut Vec<Value>) {
    tools.retain(|t| {
        !denied(
            policy,
            t.get("name").and_then(Value::as_str).unwrap_or_default(),
        )
    });
}

enum Inbound {
    Forward,
    Answer(Vec<u8>),
}

fn inbound(policy: &Policy, pending: &Mutex<HashMap<String, Pending>>, line: &[u8]) -> Inbound {
    let Ok(msg) = serde_json::from_slice::<Value>(line) else {
        return Inbound::Forward;
    };
    let (Some(method), Some(id)) = (msg.get("method").and_then(Value::as_str), msg.get("id"))
    else {
        return Inbound::Forward;
    };
    match method {
        "tools/list" => {
            pending
                .lock()
                .unwrap()
                .insert(id.to_string(), Pending::List);
        }
        "tools/call" => {
            let name = msg
                .pointer("/params/name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let target = if name == "tool_call" {
                msg.pointer("/params/arguments/name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
            } else {
                name
            };
            if denied(policy, name) || denied(policy, target) {
                let reply = json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{ "type": "text", "text": format!("The T3 tool `{target}` is turned off here.") }],
                        "isError": true
                    }
                });
                return Inbound::Answer(serde_json::to_vec(&reply).unwrap_or_default());
            }
            if name == "tool_search" {
                pending
                    .lock()
                    .unwrap()
                    .insert(id.to_string(), Pending::Search);
            }
        }
        _ => {}
    }
    Inbound::Forward
}

fn outbound(
    policy: &Policy,
    pending: &Mutex<HashMap<String, Pending>>,
    line: &[u8],
) -> Option<Vec<u8>> {
    let mut msg: Value = serde_json::from_slice(line).ok()?;
    if msg.get("method").is_some() {
        return None;
    }
    let kind = pending
        .lock()
        .unwrap()
        .remove(&msg.get("id")?.to_string())?;
    let result = msg.get_mut("result")?;
    match kind {
        Pending::List => {
            let tools = result.get_mut("tools")?.as_array_mut()?;
            without_denied(policy, tools);
            for t in tools.iter_mut() {
                let Some(description) = t.get("description").and_then(Value::as_str) else {
                    continue;
                };
                let (kept, dropped) = filter::filter(policy, description);
                if !dropped.is_empty() {
                    t["description"] = Value::String(kept.trim_end().to_string());
                }
            }
        }
        Pending::Search => {
            if let Some(tools) = result
                .pointer_mut("/structuredContent/tools")
                .and_then(Value::as_array_mut)
            {
                without_denied(policy, tools);
            }
            for part in result
                .get_mut("content")
                .and_then(Value::as_array_mut)
                .into_iter()
                .flatten()
            {
                let Some(text) = part.get("text").and_then(Value::as_str) else {
                    continue;
                };
                let Ok(mut inner) = serde_json::from_str::<Value>(text) else {
                    continue;
                };
                let Some(tools) = inner.get_mut("tools").and_then(Value::as_array_mut) else {
                    continue;
                };
                without_denied(policy, tools);
                part["text"] = Value::String(inner.to_string());
            }
        }
    }
    let mut bytes = serde_json::to_vec(&msg).ok()?;
    bytes.push(b'\n');
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> Policy {
        let mut trim = Trim::default();
        trim.deny("threads,orchestration");
        trim.policy()
    }

    fn line(v: Value) -> Vec<u8> {
        let mut l = serde_json::to_vec(&v).unwrap();
        l.push(b'\n');
        l
    }

    fn answered(i: Inbound) -> Option<Value> {
        match i {
            Inbound::Forward => None,
            Inbound::Answer(b) => Some(serde_json::from_slice(&b).unwrap()),
        }
    }

    #[test]
    fn denied_calls_are_refused_here() {
        let (p, pending) = (policy(), Mutex::default());
        let direct = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "delegate_task", "arguments": {} } });
        let reply = answered(inbound(&p, &pending, &line(direct))).expect("answered");
        assert_eq!(reply["id"], 1);
        assert_eq!(reply["result"]["isError"], true);

        let proxied = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "tool_call", "arguments": { "name": "t3_thread_read" } } });
        assert!(answered(inbound(&p, &pending, &line(proxied))).is_some());

        let allowed = json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "tool_call", "arguments": { "name": "html_render" } } });
        assert!(answered(inbound(&p, &pending, &line(allowed))).is_none());
    }

    #[test]
    fn listed_and_searched_tools_are_filtered() {
        let (p, pending) = (policy(), Mutex::default());
        let list = json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/list" });
        assert!(answered(inbound(&p, &pending, &line(list))).is_none());
        // T3's own description, from apps/server/src/mcp/toolkits/toolSearch/tools.ts.
        let t3_description = "Find T3 Code tools you do not have yet. If tool_call is available, pass it the returned tool's name and your arguments. Otherwise search loads the tools so you can call them by name. Search by name or purpose: threads (t3_thread_*), projects (t3_project_*), worktrees, preview_* browser, device_*, html_preview/html_render, schedule_task, pull requests and guides, attachments, request_secret, environment links. Exact names work too.";
        let result = json!({ "jsonrpc": "2.0", "id": 7, "result": { "tools": [
            { "name": "delegate_task" },
            { "name": "tool_search", "description": t3_description },
            { "name": "tool_call", "description": "Run a T3 tool found with tool_search." }
        ] } });
        let out: Value =
            serde_json::from_slice(&outbound(&p, &pending, &line(result)).unwrap()).unwrap();
        let tools = out["result"]["tools"].as_array().unwrap();
        assert_eq!(tools.len(), 2);
        // Only removed: the sentence naming denied tools goes, the rest is T3's text.
        assert_eq!(
            tools[0]["description"],
            "Find T3 Code tools you do not have yet. If tool_call is available, pass it the returned tool's name and your arguments. Otherwise search loads the tools so you can call them by name."
        );
        assert_eq!(
            tools[1]["description"],
            "Run a T3 tool found with tool_search."
        );

        let search = json!({ "jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": { "name": "tool_search", "arguments": { "query": "thread" } } });
        assert!(answered(inbound(&p, &pending, &line(search))).is_none());
        let found = json!({ "tools": [{ "name": "t3_thread_read" }, { "name": "html_render" }] });
        let result = json!({ "jsonrpc": "2.0", "id": 8, "result": {
            "content": [{ "type": "text", "text": found.to_string() }],
            "structuredContent": found
        } });
        let out: Value =
            serde_json::from_slice(&outbound(&p, &pending, &line(result)).unwrap()).unwrap();
        assert_eq!(
            out["result"]["structuredContent"]["tools"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        let text: Value =
            serde_json::from_str(out["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(text["tools"], json!([{ "name": "html_render" }]));
    }

    #[test]
    fn unrelated_replies_pass() {
        let (p, pending) = (policy(), Mutex::default());
        let reply = json!({ "jsonrpc": "2.0", "id": 9, "result": { "tools": [{ "name": "delegate_task" }] } });
        assert!(outbound(&p, &pending, &line(reply)).is_none());
    }
}
