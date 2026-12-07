//! T3 Code's MCP tools, the groups `--trim-deny` accepts, and the T3 features
//! named in its instructions. Shared by both wrappers.

use crate::filter::Policy;

/// Prefix of T3's tools as Claude Code names them; deny patterns use it.
pub const PREFIX: &str = "mcp__t3-code__";

/// T3 features named in prose, and the tools that make each one usable. A topic
/// counts as gone only when every listed tool is denied.
pub const TOPICS: &[(&[&str], &[&str])] = &[
    (&["delegat"], &["delegate_task"]),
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

/// T3 Code's tools as of 0.1.14, checked against T3's main branch on
/// 2026-12-06. Used to tell a tool name such as `link_issue` from other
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

/// Tool groups accepted by `--trim-deny`, as deny patterns. Each group is a
/// feature that is turned off as a whole. `environment` includes the MCP server
/// tools because T3 ships them in its environment toolkit, and `attachments`
/// includes `t3_thread_send_attachments` for the same reason.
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
            "mcp__t3-code__t3_workflow*",
        ],
    ),
    ("projects", &["mcp__t3-code__t3_project_*"]),
    ("theme", &["mcp__t3-code__t3_theme_*"]),
    (
        "environment",
        &[
            "mcp__t3-code__t3_environment_*",
            "mcp__t3-code__t3_mcp_server*",
        ],
    ),
    ("worktrees", &["mcp__t3-code__t3_worktree_*"]),
    ("devices", &["mcp__t3-code__device_*"]),
    ("schedule", &["mcp__t3-code__*schedule*"]),
    ("secrets", &["mcp__t3-code__request_secret"]),
    ("pull-requests", &["mcp__t3-code__*pull_request*"]),
    ("issues", &["mcp__t3-code__*issue*"]),
    ("ci", &["mcp__t3-code__ci_*"]),
    (
        "attachments",
        &[
            "mcp__t3-code__t3_attachment_*",
            "mcp__t3-code__t3_thread_send_attachments",
        ],
    ),
    ("pending", &["mcp__t3-code__t3_pending_request"]),
    (
        "preview",
        &["mcp__t3-code__preview_*", "mcp__t3-code__t3_preview_*"],
    ),
    ("html", &["mcp__t3-code__html_*"]),
    ("background-wait", &["mcp__t3-code__t3_background_wait"]),
    ("send-to-user", &["mcp__t3-code__send_to_user"]),
    ("feedback", &["mcp__t3-code__t3_feedback"]),
    ("t3", &["mcp__t3-code__*"]),
];

pub fn group(name: &str) -> Option<&'static [&'static str]> {
    GROUPS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, patterns)| *patterns)
}

/// Expands a comma- or space-separated deny list into patterns: a group name
/// becomes its patterns, a bare snake_case name a T3 tool, anything else is
/// kept as written (a Claude Code deny pattern such as `mcp__t3-code__*issue*`).
pub fn expand_deny(list: &str, out: &mut Vec<String>) {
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

/// The T3 tools an ACP agent reaches only through `tool_search` and `tool_call`
/// (all but the core orchestration tools) that the policy allows.
pub fn allowed_deferred(policy: &Policy) -> Vec<&'static str> {
    const CORE: &[&str] = &[
        "orchestrator_capabilities",
        "delegate_task",
        "tool_search",
        "tool_call",
    ];
    TOOLS
        .iter()
        .copied()
        .filter(|t| !CORE.contains(t) && !t.starts_with("task_"))
        .filter(|t| !policy.is_denied(&format!("{PREFIX}{t}")))
        .collect()
}

/// Prints each group and its patterns, for `--trim-help`.
pub fn print_groups() {
    for (name, patterns) in GROUPS {
        println!("  {name:<16} {}", patterns.join(" "));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::glob;

    fn covers(g: &str, tool: &str) -> bool {
        group(g)
            .unwrap()
            .iter()
            .any(|p| glob(p, &format!("{PREFIX}{tool}")))
    }

    /// Catches a T3 update whose new tools no group removes.
    #[test]
    fn every_t3_tool_is_in_a_group() {
        for tool in TOOLS {
            let grouped = GROUPS
                .iter()
                .filter(|(g, _)| *g != "t3")
                .any(|(g, _)| covers(g, tool));
            assert!(grouped, "{tool} is in no group");
        }
    }

    #[test]
    fn new_tools_are_in_their_toolkit_groups() {
        assert!(covers("environment", "t3_mcp_server_update"));
        assert!(covers("environment", "t3_mcp_servers_read"));
        assert!(covers("threads", "t3_submit_output"));
        assert!(covers("threads", "t3_workflow"));
        assert!(covers("threads", "t3_workflow_stop"));
        assert!(covers("attachments", "t3_thread_send_attachments"));
        assert!(covers("feedback", "t3_feedback"));
        assert!(!covers("attachments", "t3_thread_send"));
    }

    #[test]
    fn deny_list_expands_groups_tools_and_patterns() {
        let mut out = Vec::new();
        expand_deny("ci, link_issue,Agent mcp__x__*", &mut out);
        assert_eq!(
            out,
            [
                "mcp__t3-code__ci_*",
                "mcp__t3-code__link_issue",
                "Agent",
                "mcp__x__*"
            ]
        );
    }

    #[test]
    fn deferred_tools_follow_the_policy() {
        let mut deny = Vec::new();
        expand_deny("t3", &mut deny);
        assert!(allowed_deferred(&Policy::new(deny)).is_empty());
        let all = allowed_deferred(&Policy::new(vec![]));
        assert!(all.contains(&"html_render") && all.contains(&"t3_thread_read"));
        assert!(!all.contains(&"delegate_task") && !all.contains(&"task_status"));
    }
}
