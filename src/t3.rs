//! T3 Code's MCP tools, the groups `--trim-deny` accepts, and the T3 features
//! named in its instructions. Shared by both wrappers.

use crate::filter::{self, glob, Policy};

/// T3's MCP server.
pub const SERVER: &str = "t3-code";
/// Prefix of T3's tools as Claude Code names them; deny patterns use it.
pub const PREFIX: &str = "mcp__t3-code__";

/// T3 features named in prose, and the tools that make each one usable. A topic
/// counts as gone only when every listed tool is denied.
pub const TOPICS: &[(&[&str], &[&str])] = &[
    (&["delegat", "reviewer", "reviewers"], &["delegate_task"]),
    (
        &["thread", "threads"],
        &["t3_thread_launch", "t3_thread_read", "create_threads"],
    ),
    (
        &["pr", "prs", "pull request", "pull requests"],
        &["pull_request_create", "link_pull_request"],
    ),
    (&["issue", "issues"], &["link_issue", "create_issue"]),
    (
        &["device", "devices", "simulator", "emulator"],
        &["device_open"],
    ),
    (&["schedul"], &["schedule_task"]),
    (&["secret", "password", "pairing code"], &["request_secret"]),
    (
        &[
            "another machine",
            "linked environment",
            "linked environments",
        ],
        &["t3_environment_link"],
    ),
    (&["t3 tools", "t3 mcp tools"], TOOLS),
];

/// T3 Code's tools as of 0.1.18 (nightly 20261221.6559), read from the installed
/// app with `node tools/t3-source.mjs tools`, which also reports tools missing
/// here after an update. Used to tell a tool name such as `link_issue` from other
/// snake_case words such as `run_in_background`; names starting with `t3_`, and
/// names a specific deny pattern matches, count too, so tools added later are
/// still recognised. A test checks that every tool here belongs to a group.
pub const TOOLS: &[&str] = &[
    "ci_logs",
    "ci_rerun",
    "comment_on_issue",
    "create_issue",
    "create_threads",
    "delegate_task",
    "delete_scheduled_task",
    "device_close",
    "device_list",
    "device_open",
    "device_screenshot",
    "html_preview",
    "html_render",
    "link_issue",
    "link_pull_request",
    "link_pull_requests",
    "list_issues",
    "list_scheduled_tasks",
    "list_thread_issues",
    "list_thread_pull_requests",
    "orchestrator_capabilities",
    "preview_act",
    "preview_dialog",
    "preview_evaluate",
    "preview_navigate",
    "preview_open",
    "preview_recording_start",
    "preview_recording_stop",
    "preview_resize",
    "preview_set_appearance",
    "preview_snapshot",
    "preview_status",
    "preview_wait_for",
    "pull_request_create",
    "pull_request_list",
    "pull_request_merge",
    "pull_request_read",
    "pull_request_respond",
    "pull_request_review",
    "pull_request_update",
    "read_issue",
    "read_pull_request_guide",
    "request_secret",
    "run_scheduled_task_now",
    "schedule_task",
    "send_to_user",
    "set_issue_state",
    "t3_attachment_discard",
    "t3_attachment_prepare_upload",
    "t3_background_wait",
    "t3_environment_link",
    "t3_environment_links",
    "t3_environment_preferences_update",
    "t3_environment_read",
    "t3_environment_unlink",
    "t3_feedback",
    "t3_mcp_server_update",
    "t3_mcp_servers_read",
    "t3_pending_request",
    "t3_preview_close",
    "t3_preview_list",
    "t3_project_clone",
    "t3_project_create",
    "t3_project_delete",
    "t3_project_list",
    "t3_project_read",
    "t3_project_update",
    "t3_queue",
    "t3_submit_output",
    "t3_theme_read",
    "t3_theme_set",
    "t3_thread_configure",
    "t3_thread_force_stop",
    "t3_thread_group",
    "t3_thread_handoff",
    "t3_thread_import",
    "t3_thread_interrupt",
    "t3_thread_launch",
    "t3_thread_list",
    "t3_thread_organize",
    "t3_thread_read",
    "t3_thread_search",
    "t3_thread_send",
    "t3_thread_send_attachments",
    "t3_thread_transfer",
    "t3_thread_update",
    "t3_thread_wait",
    "t3_widget_delete",
    "t3_widget_list",
    "t3_widget_set",
    "t3_workflow",
    "t3_workflow_stop",
    "t3_worktree_handoff",
    "t3_worktree_list",
    "t3_worktree_status",
    "task_cancel",
    "task_status",
    "unlink_issue",
    "unlink_pull_request",
    "unlink_pull_requests",
    "unwatch_pull_request",
    "watch_pull_request",
    "write_pull_request_guides",
];

/// The proxies through which an ACP agent reaches T3's deferred tools.
pub const PROXIES: &[&str] = &["tool_search", "tool_call"];

/// The tools T3's ACP server declares directly. An ACP agent reaches every other
/// one, `task_cancel` included, only through PROXIES.
const ACP_DIRECT: &[&str] = &["orchestrator_capabilities", "delegate_task", "task_status"];

/// Tool groups accepted by `--trim-deny` and `--trim-keep`, as patterns. A group
/// is a feature that is turned off as a whole, and every tool is in exactly one:
/// the feature it is used for, which isn't always the T3 toolkit it ships in. So
/// a pull request's checks are in `pull-requests`, and the files sent to a thread
/// and the questions waiting in one are in `threads`.
pub const GROUPS: &[(&str, &[&str])] = &[
    (
        "orchestration",
        &[
            "mcp__t3-code__orchestrator_capabilities",
            "mcp__t3-code__delegate_task",
            "mcp__t3-code__task_*",
        ],
    ),
    (
        "threads",
        &[
            "mcp__t3-code__t3_thread_*",
            "mcp__t3-code__create_threads",
            "mcp__t3-code__t3_queue",
            "mcp__t3-code__t3_submit_output",
            "mcp__t3-code__t3_pending_request",
            "mcp__t3-code__t3_attachment_*",
        ],
    ),
    ("projects", &["mcp__t3-code__t3_project_*"]),
    ("worktrees", &["mcp__t3-code__t3_worktree_*"]),
    ("workflows", &["mcp__t3-code__t3_workflow*"]),
    (
        "pull-requests",
        &["mcp__t3-code__*pull_request*", "mcp__t3-code__ci_*"],
    ),
    ("issues", &["mcp__t3-code__*issue*"]),
    (
        "preview",
        &["mcp__t3-code__preview_*", "mcp__t3-code__t3_preview_*"],
    ),
    ("devices", &["mcp__t3-code__device_*"]),
    ("html", &["mcp__t3-code__html_*"]),
    ("send-to-user", &["mcp__t3-code__send_to_user"]),
    ("background-wait", &["mcp__t3-code__t3_background_wait"]),
    ("schedule", &["mcp__t3-code__*schedule*"]),
    ("secrets", &["mcp__t3-code__request_secret"]),
    ("environment", &["mcp__t3-code__t3_environment_*"]),
    ("mcp-servers", &["mcp__t3-code__t3_mcp_server*"]),
    ("theme", &["mcp__t3-code__t3_theme_*"]),
    ("widgets", &["mcp__t3-code__t3_widget_*"]),
    ("feedback", &["mcp__t3-code__t3_feedback"]),
    ("t3", &["mcp__t3-code__*"]),
];

/// The deny list's word for every MCP server that isn't T3's: the ones set up in
/// the harness. They are turned off whole, not tool by tool, so it has no patterns.
pub const THIRD_PARTY: &str = "third-party";

pub fn group(name: &str) -> Option<&'static [&'static str]> {
    GROUPS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, patterns)| *patterns)
}

/// Expands a comma- or space-separated list into patterns: a group name becomes
/// its patterns, a bare snake_case name a T3 tool, anything else is kept as
/// written (a Claude Code deny pattern such as `mcp__t3-code__*issue*`).
fn expand_list(list: &str, out: &mut Vec<String>) {
    for item in list
        .split([',', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if let Some(patterns) = group(item) {
            out.extend(patterns.iter().map(|p| p.to_string()));
        } else if !item.starts_with("mcp__")
            && item
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'*')
            && item.contains('_')
        {
            out.push(format!("{PREFIX}{item}"));
        } else {
            out.push(item.to_string());
        }
    }
}

/// What the wrapper removes: everything `deny` matches except what `keep` does.
/// `t3` with a keep list reads "only these T3 tools".
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Trim {
    pub deny: Vec<String>,
    pub keep: Vec<String>,
}

impl Trim {
    /// Adds a comma- or space-separated list of groups, T3 tools and patterns.
    pub fn deny(&mut self, list: &str) {
        expand_list(list, &mut self.deny);
        self.deny = filter::dedup(std::mem::take(&mut self.deny));
    }

    pub fn keep(&mut self, list: &str) {
        expand_list(list, &mut self.keep);
        self.keep = filter::dedup(std::mem::take(&mut self.keep));
    }

    pub fn is_empty(&self) -> bool {
        self.deny.is_empty()
    }

    pub fn is_denied(&self, tool: &str) -> bool {
        self.deny.iter().any(|p| glob(p, tool)) && !self.keep.iter().any(|k| glob(k, tool))
    }

    /// The same as deny rules without exceptions, which is all Claude Code's
    /// `--disallowedTools` takes. A pattern that covers a kept tool is replaced
    /// by the groups inside it that cover none, then by single tool names.
    pub fn disallowed(&self) -> Vec<String> {
        let mut out = Vec::new();
        for pattern in self.deny.iter().filter(|p| *p != THIRD_PARTY) {
            if !self.covers_kept(pattern) {
                out.push(pattern.clone());
                continue;
            }
            let groups: Vec<&str> = GROUPS
                .iter()
                .flat_map(|(_, patterns)| patterns.iter().copied())
                .filter(|g| glob(pattern, g) && !self.covers_kept(g))
                .collect();
            out.extend(groups.iter().map(|g| g.to_string()));
            out.extend(
                TOOLS
                    .iter()
                    .map(|t| format!("{PREFIX}{t}"))
                    .filter(|t| glob(pattern, t) && self.is_denied(t))
                    .filter(|t| !groups.iter().any(|g| glob(g, t))),
            );
        }
        filter::dedup(out)
    }

    /// Whether every MCP server that isn't T3's is denied. Denying a server's tools
    /// hides only those: the server still runs, and its instructions reach the
    /// model. So the wrappers turn the server itself off.
    pub fn denies_third_party(&self) -> bool {
        self.deny.iter().any(|p| p == THIRD_PARTY)
    }

    /// Third-party servers denied by name, as `mcp__<server>`.
    pub fn denied_servers(&self) -> Vec<String> {
        let kept = self.kept_servers();
        let mut denied = servers(&self.deny);
        denied.retain(|name| !kept.contains(name));
        denied
    }

    /// Third-party servers to keep although they are denied.
    pub fn kept_servers(&self) -> Vec<String> {
        servers(&self.keep)
    }

    /// Whether to turn off a third-party server set up in the harness.
    pub fn denies_server(&self, name: &str) -> bool {
        let is = |list: Vec<String>| list.iter().any(|n| n == name);
        is(self.denied_servers()) || self.denies_third_party() && !is(self.kept_servers())
    }

    /// Single third-party tools denied by name, as server and tool.
    pub fn denied_server_tools(&self) -> Vec<(&str, &str)> {
        self.deny
            .iter()
            .filter_map(|p| p.strip_prefix("mcp__")?.split_once("__"))
            .filter(|(server, tool)| *server != SERVER && !tool.contains('*'))
            .collect()
    }

    fn covers_kept(&self, pattern: &str) -> bool {
        self.keep.iter().any(|k| {
            glob(pattern, k)
                || TOOLS
                    .iter()
                    .map(|t| format!("{PREFIX}{t}"))
                    .any(|t| glob(k, &t) && glob(pattern, &t))
        })
    }

    /// Denies PROXIES when no tool is left to reach through them, else keeps
    /// them, for an ACP agent.
    pub fn settle_proxies(&mut self) {
        let needed = TOOLS
            .iter()
            .filter(|t| !ACP_DIRECT.contains(t))
            .any(|t| !self.is_denied(&format!("{PREFIX}{t}")));
        let list = if needed {
            &mut self.keep
        } else {
            &mut self.deny
        };
        list.extend(PROXIES.iter().map(|t| format!("{PREFIX}{t}")));
    }

    /// A policy with nothing but this list.
    pub fn policy(&self) -> Policy {
        Policy::new(Vec::new()).with_trim(self.clone())
    }
}

/// The third-party servers a list names, as `mcp__<server>` or `mcp__<server>__*`.
fn servers(list: &[String]) -> Vec<String> {
    list.iter()
        .filter_map(|p| p.strip_prefix("mcp__"))
        .map(|p| p.strip_suffix("__*").unwrap_or(p))
        .filter(|name| !name.is_empty() && !name.contains("__") && !name.contains('*'))
        .filter(|name| *name != SERVER)
        .map(String::from)
        .collect()
}

/// Prints each group and its patterns, for `--trim-help`.
pub fn print_groups() {
    for (name, patterns) in GROUPS {
        println!("  {name:<16} {}", patterns.join(" "));
    }
    println!("  {THIRD_PARTY:<16} every MCP server that isn't T3's");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covers(g: &str, tool: &str) -> bool {
        group(g)
            .unwrap()
            .iter()
            .any(|p| glob(p, &format!("{PREFIX}{tool}")))
    }

    /// Catches a T3 update whose new tools no group removes, and overlaps.
    #[test]
    fn every_t3_tool_is_in_exactly_one_group() {
        for tool in TOOLS {
            let groups: Vec<&str> = GROUPS
                .iter()
                .map(|(g, _)| *g)
                .filter(|g| *g != "t3" && covers(g, tool))
                .collect();
            assert_eq!(groups.len(), 1, "{tool} is in {groups:?}");
        }
    }

    #[test]
    fn the_docs_list_every_tool() {
        let docs = include_str!("../docs/tools.md");
        for tool in TOOLS {
            let in_docs = |g: &str| docs.contains(&format!("| `{tool}` | `{g}` |"));
            assert!(
                GROUPS.iter().any(|(g, _)| in_docs(g) && covers(g, tool)),
                "{tool} is missing or in another group"
            );
        }
        let readme = include_str!("../README.md");
        for (g, _) in GROUPS {
            assert!(readme.contains(&format!("| `{g}` |")), "{g}");
        }
    }

    #[test]
    fn tools_are_in_the_group_of_their_feature() {
        for (g, tool) in [
            ("pull-requests", "ci_logs"),
            ("pull-requests", "watch_pull_request"),
            ("threads", "t3_submit_output"),
            ("threads", "t3_thread_send_attachments"),
            ("threads", "t3_attachment_prepare_upload"),
            ("threads", "t3_pending_request"),
            ("workflows", "t3_workflow_stop"),
            ("mcp-servers", "t3_mcp_servers_read"),
            ("environment", "t3_environment_read"),
            ("widgets", "t3_widget_set"),
        ] {
            assert!(covers(g, tool), "{tool} is not in {g}");
        }
    }

    #[test]
    fn third_party_servers_are_told_from_tools() {
        let t = trim("t3,mcp__a,mcp__b__*,mcp__c__search,mcp__*,Agent", "");
        assert_eq!(t.denied_servers(), ["a", "b"]);
        assert_eq!(t.denied_server_tools(), [("c", "search")]);
        assert!(t.denies_server("a") && !t.denies_server("c") && !t.denies_third_party());
    }

    #[test]
    fn third_party_covers_every_server_but_kept_ones() {
        let t = trim("t3,third-party", "html,mcp__a");
        assert!(t.denies_third_party());
        assert!(t.denies_server("any") && !t.denies_server("a"));
        // Not a tool rule: T3's own tools and Claude Code's list don't see it.
        assert!(!t.is_denied("mcp__t3-code__html_render"));
        assert!(!t.disallowed().contains(&THIRD_PARTY.to_string()));

        let t = trim("mcp__a,mcp__b", "mcp__a");
        assert_eq!(t.denied_servers(), ["b"]);
    }

    /// A whole group can go except a few of its tools, without naming the rest.
    #[test]
    fn a_group_can_go_except_a_few_tools() {
        let t = trim("pull-requests,threads", "ci_logs,t3_thread_read");
        for (tool, denied) in [
            ("ci_logs", false),
            ("t3_thread_read", false),
            ("ci_rerun", true),
            ("pull_request_merge", true),
            ("t3_thread_send", true),
            ("t3_pending_request", true),
            ("html_render", false),
        ] {
            let full = format!("{PREFIX}{tool}");
            assert_eq!(t.is_denied(&full), denied, "{tool}");
            assert_eq!(
                t.disallowed().iter().any(|r| glob(r, &full)),
                denied,
                "{tool}"
            );
        }
    }

    #[test]
    fn deny_list_expands_groups_tools_and_patterns() {
        let mut out = Vec::new();
        expand_list("devices, link_issue,Agent mcp__x__*", &mut out);
        assert_eq!(
            out,
            [
                "mcp__t3-code__device_*",
                "mcp__t3-code__link_issue",
                "Agent",
                "mcp__x__*"
            ]
        );
    }

    fn trim(deny: &str, keep: &str) -> Trim {
        let mut t = Trim::default();
        t.deny(deny);
        t.keep(keep);
        t
    }

    /// Every T3 tool the exception-free rules leave is one the list allows.
    #[test]
    fn disallowed_rules_match_the_list() {
        for (deny, keep) in [
            ("t3", "delegate_task,t3_thread_read,html,t3_project_list"),
            ("threads,pull-requests", "t3_thread_launch,ci_logs"),
            ("t3", "threads"),
            ("threads,projects,Agent", ""),
            ("t3", ""),
        ] {
            let t = trim(deny, keep);
            let rules = t.disallowed();
            for tool in TOOLS {
                let full = format!("{PREFIX}{tool}");
                assert_eq!(
                    rules.iter().any(|r| glob(r, &full)),
                    t.is_denied(&full),
                    "{tool} with deny {deny}, keep {keep}: {rules:?}"
                );
            }
        }
    }

    #[test]
    fn disallowed_keeps_whole_groups_as_patterns() {
        // Patterns also cover tools T3 adds to a group later.
        let rules = trim("t3,Agent", "t3_thread_read").disallowed();
        assert!(rules.contains(&"mcp__t3-code__*pull_request*".to_string()));
        assert!(rules.contains(&"mcp__t3-code__t3_widget_*".to_string()));
        assert!(rules.contains(&"mcp__t3-code__t3_thread_send".to_string()));
        assert!(rules.contains(&"Agent".to_string()));
        assert!(!rules.contains(&"mcp__t3-code__*".to_string()));
        assert_eq!(
            trim("devices,link_issue", "").disallowed(),
            ["mcp__t3-code__device_*", "mcp__t3-code__link_issue"]
        );
    }

    #[test]
    fn proxies_stay_while_a_deferred_tool_is_allowed() {
        let denied = |keep: &str| {
            let mut t = trim("t3", keep);
            t.settle_proxies();
            t.is_denied("mcp__t3-code__tool_call")
        };
        assert!(denied(""));
        assert!(denied(
            "delegate_task,orchestrator_capabilities,task_status"
        ));
        // task_cancel is not declared directly, so it needs the proxies.
        assert!(!denied("delegate_task,task_cancel"));
        assert!(!denied("html"));
    }
}
