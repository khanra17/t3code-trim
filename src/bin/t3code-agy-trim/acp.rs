//! Rewrites the ACP requests T3 Code sends to `agy acp`. T3 adds three things to
//! an Antigravity session:
//! - `<t3_code_instructions>` at the start of a `session/prompt`'s text;
//! - `<pull_request_linking>` as `_meta.antigravity.systemPrompt.append` in the
//!   session requests;
//! - its `t3-code` MCP server in the session requests' `mcpServers`.
//!
//! Each is filtered with the deny list; everything else passes unchanged. The
//! wrapper only removes T3's text and never writes any, so a change in T3's
//! wording reaches the model as T3 wrote it, minus what the filter drops.

use std::env;
use std::path::PathBuf;

use serde_json::{Map, Value};
use t3code_trim::filter::{self, Policy};
use t3code_trim::sys;
use t3code_trim::t3::{self, Trim};

use crate::mcp;

/// Requests that carry `mcpServers` and `_meta`.
const SESSION_METHODS: [&str; 4] = [
    "session/new",
    "session/load",
    "session/resume",
    "session/fork",
];
pub const T3_SERVER: &str = t3::SERVER;
const OPEN_TAG: &str = "<t3_code_instructions>";
const CLOSE_TAG: &str = "</t3_code_instructions>";
/// T3's fallback for calling its tools from a terminal when its MCP server is
/// missing. It goes around the deny list, and the wrapper serves those tools.
const FALLBACK: &[&str] = &["T3_ACP_MCP_", "acp-mcp-call"];

pub struct Rewriter {
    /// For T3's instructions: the deny list plus Claude Code's tool names, which
    /// T3 mentions but Antigravity doesn't have.
    prose: Policy,
    /// For the T3 MCP server's tools: the deny and keep lists, with `tool_search`
    /// and `tool_call` settled.
    tools: Trim,
    /// T3's server is already in the profile's mcp_config.json (agent mode), so
    /// the one passed over ACP goes.
    pub t3_server_in_profile: bool,
    pub log: Option<PathBuf>,
}

impl Rewriter {
    pub fn new(trim: Trim) -> Self {
        let mut tools = trim;
        let markers: &[&'static str] = if tools.is_empty() { &[] } else { FALLBACK };
        tools.settle_proxies();
        let claude_tools = filter::CLAUDE_TOOLS.iter().map(|t| t.to_string());
        Rewriter {
            prose: Policy::new(claude_tools.collect())
                .with_trim(tools.clone())
                .with_markers(markers),
            tools,
            t3_server_in_profile: false,
            log: None,
        }
    }

    /// The lists for the MCP filter.
    pub fn mcp_trim(&self) -> &Trim {
        &self.tools
    }

    /// Every tool T3's ACP server declares directly is denied.
    fn denies_server(&self) -> bool {
        [
            "tool_search",
            "tool_call",
            "delegate_task",
            "orchestrator_capabilities",
            "task_status",
        ]
        .iter()
        .all(|t| self.tools.is_denied(&format!("{}{t}", t3::PREFIX)))
    }

    /// Filters a `<t3_code_instructions>` block.
    pub fn instructions(&self, block: &str, removed: &mut Vec<String>) -> String {
        let (out, dropped) = filter::filter(&self.prose, block);
        removed.extend(dropped);
        out
    }

    /// Returns the rewritten line when it is a request with something to change.
    pub fn rewrite(&self, line: &[u8]) -> Option<Vec<u8>> {
        if !line.windows(9).any(|w| w == b"\"session/") {
            return None;
        }
        let mut msg: Value = serde_json::from_slice(line).ok()?;
        let method = msg.get("method")?.as_str()?.to_string();
        let params = msg.get_mut("params")?.as_object_mut()?;
        let mut removed = Vec::new();
        if SESSION_METHODS.contains(&method.as_str()) {
            self.rewrite_append(params, &mut removed);
            self.rewrite_servers(params, &mut removed);
        } else if method == "session/prompt" {
            self.rewrite_prompt(params, &mut removed);
        }
        if removed.is_empty() {
            return None;
        }
        let out = sys::json_line(&msg, line)?;
        sys::log_removed(
            self.log.as_deref(),
            &method,
            line.len(),
            out.len(),
            &removed,
        );
        Some(out)
    }

    fn rewrite_prompt(&self, params: &mut Map<String, Value>, removed: &mut Vec<String>) {
        let Some(prompt) = params.get_mut("prompt").and_then(Value::as_array_mut) else {
            return;
        };
        for block in prompt.iter_mut() {
            let Some(text) = block.get("text").and_then(Value::as_str) else {
                continue;
            };
            let Some(start) = text.find(OPEN_TAG) else {
                continue;
            };
            let Some(end) = text[start..]
                .find(CLOSE_TAG)
                .map(|e| start + e + CLOSE_TAG.len())
            else {
                continue;
            };
            let filtered = self.instructions(&text[start..end], removed);
            block["text"] =
                Value::String(format!("{}{}{}", &text[..start], filtered, &text[end..]));
        }
    }

    /// T3's `<pull_request_linking>` append: filtered like the instructions,
    /// removed when nothing is left.
    fn rewrite_append(&self, params: &mut Map<String, Value>, removed: &mut Vec<String>) {
        let Some(ag) = params
            .get_mut("_meta")
            .and_then(|m| m.get_mut("antigravity"))
            .and_then(Value::as_object_mut)
        else {
            return;
        };
        let Some(append) = ag
            .get("systemPrompt")
            .and_then(|s| s.get("append"))
            .and_then(Value::as_str)
        else {
            return;
        };
        let (out, dropped) = filter::filter(&self.prose, append);
        if dropped.is_empty() {
            return;
        }
        removed.extend(dropped);
        if out.trim().is_empty() {
            ag.remove("systemPrompt");
        } else {
            ag["systemPrompt"]["append"] = Value::String(out);
        }
    }

    /// Removes T3's MCP server when all its tools are denied or it is already in
    /// the profile, otherwise runs it through this executable to hide the denied
    /// ones.
    fn rewrite_servers(&self, params: &mut Map<String, Value>, removed: &mut Vec<String>) {
        let Some(servers) = params.get_mut("mcpServers").and_then(Value::as_array_mut) else {
            return;
        };
        let Ok(me) = env::current_exe() else {
            return;
        };
        let drop_server = self.denies_server() || self.t3_server_in_profile;
        let denied = self.tools.denied_servers();
        servers.retain_mut(|s| {
            let name = s.get("name").and_then(Value::as_str).unwrap_or_default();
            if name != T3_SERVER {
                // One set up in T3 itself: off only when denied by name.
                let keep = !denied.iter().any(|d| d == name);
                if !keep {
                    removed.push(format!("mcpServer {name}"));
                }
                return keep;
            }
            if drop_server {
                removed.push("mcpServer t3-code".into());
                return false;
            }
            let Some(command) = s.get("command").and_then(Value::as_str).map(String::from) else {
                removed.push("t3-code over http: not filtered".into());
                return true;
            };
            let mut args = vec![Value::from(mcp::FLAG), Value::from(command)];
            args.extend(
                s.get("args")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default(),
            );
            s["command"] = Value::from(me.to_string_lossy());
            s["args"] = Value::Array(args);
            let lists = [
                (mcp::DENY_ENV, &self.tools.deny),
                (mcp::KEEP_ENV, &self.tools.keep),
            ]
            .map(|(name, list)| serde_json::json!({ "name": name, "value": list.join(",") }));
            match s.get_mut("env").and_then(Value::as_array_mut) {
                Some(env) => env.extend(lists),
                None => s["env"] = Value::Array(lists.to_vec()),
            }
            removed.push("t3-code tools filtered".into());
            true
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// T3's `<t3_code_instructions>` for an Antigravity thread in default mode,
    /// with T3 tools, browser access and deferred tool exposure, built by T3
    /// 0.1.18's own code (`node tools/t3-source.mjs fixtures`).
    const INSTRUCTIONS: &str = include_str!("../../../tests/fixtures/t3-acp-instructions.txt");
    /// T3's `_meta.antigravity.systemPrompt.append`.
    const APPEND: &str = include_str!("../../../tests/fixtures/t3-acp-append.txt");

    /// Every group except previews, HTML views, background waits and `send_to_user`.
    const USER_DENY: &str = "orchestration,threads,projects,theme,environment,worktrees,devices,schedule,secrets,pull-requests,issues,workflows,mcp-servers,feedback";

    fn rewriter(list: &str) -> Rewriter {
        rewriter_keeping(list, "")
    }

    fn rewriter_keeping(deny: &str, keep: &str) -> Rewriter {
        let mut trim = Trim::default();
        trim.deny(deny);
        trim.keep(keep);
        Rewriter::new(trim)
    }

    fn assert_has(out: &str, items: &[&str]) {
        for i in items {
            assert!(out.contains(i), "missing: {i}\n---\n{out}");
        }
    }
    fn assert_lacks(out: &str, items: &[&str]) {
        for i in items {
            assert!(!out.contains(i), "still has: {i}\n---\n{out}");
        }
    }

    #[test]
    fn instructions_keep_only_allowed_tools() {
        let mut removed = Vec::new();
        let out = rewriter(USER_DENY).instructions(INSTRUCTIONS, &mut removed);
        assert_lacks(
            &out,
            &[
                "delegate_task",
                "orchestrator_capabilities",
                "task_cancel",
                "t3_thread_",
                "create_threads",
                "t3_environment_link",
                "request_secret",
                "schedule_task",
                "t3_mcp_server_update",
                "Claude `Agent`",
                "Workflow only when asked",
                "ACP fallback",
                "`t3_project_*`",
            ],
        );
        assert_has(
            &out,
            &[
                "<t3_code_instructions>",
                "## T3 Code interaction mode: Default",
                "## T3 Code browser",
                "## T3 Code orchestration",
                "Ordinary coding tasks need no T3 tools.",
                "T3 tools may load late.",
                "### Visuals and preview",
                "`html_render`",
                "Deferred T3 tools: only core orchestration tools, `tool_search`, and `tool_call` are declared directly.",
                "</t3_code_instructions>",
            ],
        );
        assert!(!out.contains("\n\n\n"));
    }

    /// Only delegation and reading or continuing a thread, everything else off.
    const DELEGATES: &str = "orchestration,t3_thread_read,t3_thread_send";

    #[test]
    fn keep_list_leaves_only_its_rules() {
        let out = rewriter_keeping("t3", DELEGATES).instructions(INSTRUCTIONS, &mut Vec::new());
        assert_lacks(
            &out,
            &[
                "preview_",
                "## T3 Code browser",
                "### Visuals and preview",
                "html_",
                "Claude `Agent`",
                "Workflow",
                "ScheduleWakeup",
                "Monitor",
                "t3_thread_launch",
                "t3_thread_interrupt",
                "t3_thread_organize",
                "pull requests",
                "ACP fallback",
                "acp-mcp-call",
            ],
        );
        assert_has(
            &out,
            &[
                "- Use `delegate_task` for another provider's model (native types too),",
                "Background agent: `delegate_task`.",
                "Never switch unasked or fall back to native tools or CLIs.",
                "Never make a child's checkout in the shell or in `task`.",
                "continue the delegate's thread with `t3_thread_send`",
                "Don't poll it (`task_status`, `sleep`, watchers).",
                "Stop a delegate run you replace or no longer need with `task_cancel`.",
                "`t3_thread_read` it before you answer about it.",
                "optional tools like `t3_thread_*`, etc.), call `tool_search` to get its schema",
            ],
        );
        assert!(!out.contains("\n\n\n"));
    }

    fn word_list(text: &str) -> Vec<&str> {
        text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .filter(|w| !w.is_empty())
            .collect()
    }

    /// The wrapper never writes instructions: what it sends is T3's words, in
    /// T3's order, and agent mode changes nothing in the text.
    #[test]
    fn instructions_are_only_removed_from() {
        for (deny, keep) in [(USER_DENY, ""), ("t3", DELEGATES)] {
            let mut r = rewriter_keeping(deny, keep);
            let out = r.instructions(INSTRUCTIONS, &mut Vec::new());
            let mut original = word_list(INSTRUCTIONS).into_iter();
            for word in word_list(&out) {
                assert!(original.any(|w| w == word), "not T3's text: {word}");
            }
            r.t3_server_in_profile = true;
            assert_eq!(r.instructions(INSTRUCTIONS, &mut Vec::new()), out);
        }
    }

    #[test]
    fn denying_every_t3_tool_drops_the_paragraph() {
        let out = rewriter("t3").instructions(INSTRUCTIONS, &mut Vec::new());
        assert_lacks(
            &out,
            &[
                "Deferred T3 tools",
                "tool_search",
                "html_render",
                "preview_",
            ],
        );
        assert_has(&out, &["## T3 Code interaction mode: Default"]);
    }

    fn session_new() -> Vec<u8> {
        let msg = json!({
            "jsonrpc": "2.0", "id": 1, "method": "session/new",
            "params": {
                "cwd": "/work/app",
                "mcpServers": [
                    { "name": "other", "command": "x", "args": [], "env": [] },
                    { "name": "t3-code", "command": "node", "args": ["bridge.js"], "env": [{ "name": "A", "value": "1" }] }
                ],
                "_meta": { "antigravity": { "systemPrompt": { "append": APPEND } } }
            }
        });
        let mut line = serde_json::to_vec(&msg).unwrap();
        line.extend_from_slice(b"\r\n");
        line
    }

    fn parse(line: &[u8]) -> Value {
        serde_json::from_slice(line).unwrap()
    }

    #[test]
    fn session_new_filters_server_and_append() {
        let out = rewriter(USER_DENY)
            .rewrite(&session_new())
            .expect("rewritten");
        assert!(out.ends_with(b"\r\n"));
        let msg = parse(&out);
        let servers = msg
            .pointer("/params/mcpServers")
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(
            servers[0],
            json!({ "name": "other", "command": "x", "args": [], "env": [] })
        );
        let t3 = &servers[1];
        assert_eq!(t3["args"], json!([mcp::FLAG, "node", "bridge.js"]));
        assert_eq!(t3["env"][1]["name"], mcp::DENY_ENV);
        assert!(t3["env"][1]["value"]
            .as_str()
            .unwrap()
            .contains("mcp__t3-code__t3_thread_*"));
        // html and preview tools are allowed, so the proxies to reach them stay.
        assert_eq!(t3["env"][2]["name"], mcp::KEEP_ENV);
        assert!(t3["env"][2]["value"]
            .as_str()
            .unwrap()
            .contains("mcp__t3-code__tool_call"));
        // Pull requests and issues are denied, so nothing of the append is left.
        assert!(msg
            .pointer("/params/_meta/antigravity/systemPrompt")
            .is_none());
    }

    #[test]
    fn session_new_drops_server_when_unneeded() {
        let msg = parse(&rewriter("t3").rewrite(&session_new()).unwrap());
        assert_eq!(
            msg.pointer("/params/mcpServers")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            1
        );

        let msg = parse(&rewriter("t3,mcp__other").rewrite(&session_new()).unwrap());
        assert_eq!(msg.pointer("/params/mcpServers").unwrap(), &json!([]));

        let mut r = rewriter(&format!("{USER_DENY},third-party"));
        r.t3_server_in_profile = true;
        let msg = parse(&r.rewrite(&session_new()).unwrap());
        assert_eq!(msg.pointer("/params/mcpServers/0/name").unwrap(), "other");
        assert_eq!(
            msg.pointer("/params/mcpServers")
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn allowed_append_stays() {
        let msg = parse(
            &rewriter("ci_logs,ci_rerun")
                .rewrite(&session_new())
                .unwrap(),
        );
        let append = msg
            .pointer("/params/_meta/antigravity/systemPrompt/append")
            .unwrap();
        let append = append.as_str().unwrap();
        assert_has(append, &["<pull_request_linking>", "link_pull_request"]);
        assert_lacks(append, &["ci_logs"]);
    }

    fn prompt(text: &str) -> Vec<u8> {
        let msg = json!({
            "jsonrpc": "2.0", "id": 2, "method": "session/prompt",
            "params": { "sessionId": "s", "prompt": [{ "type": "text", "text": text }] }
        });
        let mut line = serde_json::to_vec(&msg).unwrap();
        line.push(b'\n');
        line
    }

    #[test]
    fn prompt_instructions_are_filtered_and_request_kept() {
        let text = format!(
            "{}\n\n<user_request>\nhi `delegate_task`\n</user_request>",
            INSTRUCTIONS.trim_end()
        );
        let msg = parse(&rewriter(USER_DENY).rewrite(&prompt(&text)).unwrap());
        let out = msg
            .pointer("/params/prompt/0/text")
            .unwrap()
            .as_str()
            .unwrap();
        assert!(!out[..out.find("<user_request>").unwrap()].contains("delegate_task"));
        assert!(out.ends_with("<user_request>\nhi `delegate_task`\n</user_request>"));
    }

    #[test]
    fn other_lines_pass_untouched() {
        let r = rewriter(USER_DENY);
        assert!(r
            .rewrite(b"{\"jsonrpc\":\"2.0\",\"id\":0,\"method\":\"initialize\"}\n")
            .is_none());
        assert!(r.rewrite(b"not json \"session/new\"\n").is_none());
        assert!(r.rewrite(&prompt("no instructions here")).is_none());
    }
}
