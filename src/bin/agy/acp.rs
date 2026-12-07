//! Rewrites the ACP requests T3 Code sends to `agy acp`. T3 adds three things to
//! an Antigravity session:
//! - `<t3_code_instructions>` at the start of a `session/prompt`'s text;
//! - `<pull_request_linking>` as `_meta.antigravity.systemPrompt.append` in the
//!   session requests;
//! - its `t3-code` MCP server in the session requests' `mcpServers`.
//!
//! Each is filtered with the deny list; everything else passes unchanged.

use std::env;
use std::path::PathBuf;

use serde_json::{Map, Value};
use t3code_trim::filter::{self, Policy};
use t3code_trim::{sys, t3};

use crate::mcp;

/// Requests that carry `mcpServers` and `_meta`.
const SESSION_METHODS: [&str; 4] = [
    "session/new",
    "session/load",
    "session/resume",
    "session/fork",
];
pub const T3_SERVER: &str = "t3-code";
const OPEN_TAG: &str = "<t3_code_instructions>";
const CLOSE_TAG: &str = "</t3_code_instructions>";
/// Start of T3's paragraph on deferred tools, which lists every tool family.
const DEFERRED_PARAGRAPH: &str = "Deferred T3 tools:";

pub struct Rewriter {
    /// For T3's instructions: the deny list plus Claude Code's tool names, which
    /// T3 mentions but Antigravity doesn't have.
    prose: Policy,
    /// For the T3 MCP server's tools.
    tools: Policy,
    /// Passed to the MCP filter.
    deny: Vec<String>,
    /// Deferred T3 tools still allowed, reached through `tool_search`/`tool_call`.
    deferred: Vec<&'static str>,
    /// T3's server is already in the profile's mcp_config.json (agent mode), so
    /// the one passed over ACP goes.
    pub t3_server_in_profile: bool,
    /// Tell the agent its workspace in the first prompt of a new session. Only
    /// needed for an agent with `excludeDefaultComponents: true`, which gets no
    /// <user_information>.
    pub workspace_hint: bool,
    pub log: Option<PathBuf>,
    pending_hint: Option<String>,
}

impl Rewriter {
    pub fn new(deny: Vec<String>) -> Self {
        let tools = Policy::new(deny.clone());
        let deferred = t3::allowed_deferred(&tools);
        let mut deny = deny;
        if deferred.is_empty() {
            // Nothing left to search for or call through the proxy.
            deny.push(format!("{}tool_search", t3::PREFIX));
            deny.push(format!("{}tool_call", t3::PREFIX));
        }
        let mut prose = deny.clone();
        prose.extend(filter::CLAUDE_TOOLS.iter().map(|t| t.to_string()));
        Rewriter {
            prose: Policy::new(prose),
            tools: Policy::new(deny.clone()),
            deny,
            deferred,
            t3_server_in_profile: false,
            workspace_hint: false,
            log: None,
            pending_hint: None,
        }
    }

    /// Deny patterns for the MCP filter: the deny list, plus `tool_search` and
    /// `tool_call` when no deferred tool is left to reach through them.
    pub fn mcp_deny(&self) -> &[String] {
        &self.deny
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

    /// T3's paragraph on deferred tools, listing only the allowed ones.
    fn deferred_paragraph(&self) -> Option<String> {
        if self.deferred.is_empty() {
            return None;
        }
        let tools = families(&self.deferred);
        Some(if self.t3_server_in_profile {
            format!(
                "T3 tools, such as {tools}, are on MCP server `t3-code`: call_mcp_tool with ToolName `tool_search` (Arguments `{{\"query\": ...}}`) returns a tool's schema, and ToolName `tool_call` (Arguments `{{\"name\": ..., \"arguments\": {{...}}}}`) runs it."
            )
        } else {
            format!(
                "T3 tools not declared directly, such as {tools}: call `tool_search` to get a tool's schema and `tool_call({{ name, arguments }})` to run it."
            )
        })
    }

    /// Filters a `<t3_code_instructions>` block.
    pub fn instructions(&self, block: &str, removed: &mut Vec<String>) -> String {
        let mut text = String::with_capacity(block.len());
        for line in block.split_inclusive('\n') {
            if line.trim_start().starts_with(DEFERRED_PARAGRAPH) {
                if let Some(p) = self.deferred_paragraph() {
                    text.push_str(&p);
                    text.push_str(if line.ends_with('\n') { "\n" } else { "" });
                }
                removed.push("deferred tools paragraph (rewritten)".into());
                continue;
            }
            text.push_str(line);
        }
        let (out, dropped) = filter::filter(&self.prose, &text);
        removed.extend(dropped);
        out
    }

    /// Returns the rewritten line when it is a request with something to change.
    pub fn rewrite(&mut self, line: &[u8]) -> Option<Vec<u8>> {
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
            if self.workspace_hint && method == "session/new" {
                self.pending_hint = params
                    .get("cwd")
                    .and_then(Value::as_str)
                    .map(|cwd| format!("<workspace>{cwd}</workspace>\n"));
            }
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

    fn rewrite_prompt(&mut self, params: &mut Map<String, Value>, removed: &mut Vec<String>) {
        let Some(prompt) = params.get_mut("prompt").and_then(Value::as_array_mut) else {
            return;
        };
        if let Some(hint) = self.pending_hint.take() {
            let first_text = prompt
                .iter_mut()
                .find(|b| b.get("type").and_then(Value::as_str) == Some("text"));
            if let Some(block) = first_text {
                let text = block
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                block["text"] = Value::String(format!("{hint}{text}"));
                removed.push("(workspace hint added)".into());
            }
        }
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
        servers.retain_mut(|s| {
            if s.get("name").and_then(Value::as_str) != Some(T3_SERVER) {
                return true;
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
            let deny = serde_json::json!({ "name": mcp::DENY_ENV, "value": self.deny.join(",") });
            match s.get_mut("env").and_then(Value::as_array_mut) {
                Some(env) => env.push(deny),
                None => s["env"] = Value::Array(vec![deny]),
            }
            removed.push("t3-code tools filtered".into());
            true
        });
    }
}

/// `preview_act, preview_open` -> `preview_*`, `t3_preview_list, t3_preview_close`
/// -> `t3_preview_*`; single names stay as they are.
fn families(tools: &[&str]) -> String {
    let prefix = |t: &str| {
        let keep = if t.starts_with("t3_") { 2 } else { 1 };
        t.split('_').take(keep).collect::<Vec<_>>().join("_")
    };
    let mut out: Vec<String> = Vec::new();
    for t in tools {
        let p = prefix(t);
        let shared = tools.iter().filter(|o| prefix(o) == p).count() > 1;
        let name = if shared {
            format!("`{p}_*`")
        } else {
            format!("`{t}`")
        };
        if !out.contains(&name) {
            out.push(name);
        }
    }
    out.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// T3's `<t3_code_instructions>` for an Antigravity thread in default mode,
    /// with T3 tools and deferred tool exposure, built from T3's
    /// orchestrationInstructions.ts (main, 2026-12-06).
    const INSTRUCTIONS: &str = include_str!("../../../tests/fixtures/t3-acp-instructions.txt");
    /// T3's `_meta.antigravity.systemPrompt.append`.
    const APPEND: &str = include_str!("../../../tests/fixtures/t3-acp-append.txt");

    /// Every group except previews, HTML views, background waits and `send_to_user`.
    const USER_DENY: &str = "orchestration,threads,projects,theme,environment,worktrees,devices,schedule,secrets,pull-requests,issues,ci,attachments,pending,feedback";

    fn rewriter(list: &str) -> Rewriter {
        let mut deny = Vec::new();
        t3::expand_deny(list, &mut deny);
        Rewriter::new(deny)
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
                "T3 tools not declared directly, such as `html_*`, `preview_*`",
                "`tool_search`",
                "</t3_code_instructions>",
            ],
        );
        assert!(!out.contains("\n\n\n"));
    }

    #[test]
    fn agent_mode_points_to_call_mcp_tool() {
        let mut r = rewriter(USER_DENY);
        r.t3_server_in_profile = true;
        let out = r.instructions(INSTRUCTIONS, &mut Vec::new());
        assert_has(
            &out,
            &["are on MCP server `t3-code`: call_mcp_tool with ToolName `tool_search`"],
        );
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

        let mut r = rewriter(USER_DENY);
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
        let msg = parse(&rewriter("ci").rewrite(&session_new()).unwrap());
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
    fn workspace_hint_goes_in_the_first_prompt_only() {
        let mut r = rewriter(USER_DENY);
        r.workspace_hint = true;
        r.rewrite(&session_new()).unwrap();
        let first = parse(&r.rewrite(&prompt("hello")).unwrap());
        assert_eq!(
            first.pointer("/params/prompt/0/text").unwrap(),
            "<workspace>/work/app</workspace>\nhello"
        );
        assert!(r.rewrite(&prompt("again")).is_none());
    }

    #[test]
    fn other_lines_pass_untouched() {
        let mut r = rewriter(USER_DENY);
        assert!(r
            .rewrite(b"{\"jsonrpc\":\"2.0\",\"id\":0,\"method\":\"initialize\"}\n")
            .is_none());
        assert!(r.rewrite(b"not json \"session/new\"\n").is_none());
        assert!(r.rewrite(&prompt("no instructions here")).is_none());
    }

    #[test]
    fn families_collapse_shared_prefixes() {
        let tools = [
            "preview_act",
            "preview_open",
            "t3_preview_list",
            "t3_preview_close",
            "html_render",
            "send_to_user",
        ];
        assert_eq!(
            families(&tools),
            "`preview_*`, `t3_preview_*`, `html_render`, `send_to_user`"
        );
    }
}
