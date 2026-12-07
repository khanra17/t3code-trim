//! Removes the parts of T3 Code's instructions that only concern denied tools.
//! Used on Claude Code's appended system prompt and on the instruction block
//! T3 puts in Antigravity's prompts.
//!
//! Decisions key on tool names, which change far less often than wording:
//!
//! 1. Every line is split into sentences (periods inside `code` are ignored).
//!    Each sentence's tool references are found: `mcp__server__tool` names,
//!    snake_case names such as `link_pull_request` or `preview_*` (checked as
//!    `mcp__t3-code__<name>` and as written), and Claude Code's own tool names
//!    such as `Agent` or `Workflow`.
//! 2. A line is dropped when its first sentence names a denied tool, when every
//!    tool it names is denied, or when its first sentence names no available
//!    tool and is about a T3 feature whose tools are all denied (threads,
//!    delegates, PRs, issues, devices, schedules, secrets, linked machines).
//! 3. Otherwise only sentences naming a denied tool are dropped, plus the
//!    tool-free sentences right after them, which continue the same thought.
//!    Sentences naming only available tools, such as Claude's own `Agent`, stay.
//! 4. A tag block (`<pull_request_linking>`) or heading left with no content is
//!    removed with it.

use crate::t3::{PREFIX as T3_PREFIX, TOOLS as T3_TOOLS, TOPICS};

pub struct Policy {
    patterns: Vec<String>,
}

/// Claude Code's own tool names, recognised in prose without backticks.
/// Common English words (Read, Edit, Write, Skill) are left out on purpose.
pub const CLAUDE_TOOLS: &[&str] = &[
    "Agent",
    "AskUserQuestion",
    "Artifact",
    "Bash",
    "CronCreate",
    "CronDelete",
    "CronList",
    "DesignSync",
    "EnterPlanMode",
    "EnterWorktree",
    "ExitPlanMode",
    "ExitWorktree",
    "Glob",
    "Grep",
    "ListAgents",
    "Monitor",
    "NotebookEdit",
    "PowerShell",
    "PushNotification",
    "RemoteTrigger",
    "ReportFindings",
    "ScheduleWakeup",
    "SendFeedback",
    "SendMessage",
    "TaskStop",
    "ToolSearch",
    "WebFetch",
    "WebSearch",
    "Workflow",
];

impl Policy {
    pub fn new(patterns: Vec<String>) -> Self {
        // `Agent(Plan)`-style rules restrict an input, not the tool, so they never hide a tool.
        let patterns = patterns
            .into_iter()
            .filter(|p| !p.contains('(') && !p.is_empty())
            .collect();
        Policy { patterns }
    }

    pub fn is_denied(&self, tool: &str) -> bool {
        self.patterns.iter().any(|p| glob(p, tool))
    }

    fn short_denied(&self, short: &str) -> bool {
        let probe = short.replace('*', "x");
        self.is_denied(&format!("{T3_PREFIX}{probe}")) || self.is_denied(&probe)
    }

    /// Whether a snake_case word names a T3 tool (see T3_TOOLS).
    fn is_t3_tool(&self, short: &str) -> bool {
        if short.starts_with("t3_") || T3_TOOLS.iter().any(|t| glob(short, t)) {
            return true;
        }
        let full = format!("{T3_PREFIX}{}", short.replace('*', "x"));
        self.patterns
            .iter()
            .filter(|p| !(p.as_str() == "*" || p.ends_with("__*")))
            .any(|p| glob(p, &full))
    }
}

#[derive(Default)]
struct Refs {
    denied: bool,
    available: bool,
}

fn refs(policy: &Policy, sentence: &str) -> Refs {
    let mut r = Refs::default();
    for raw in
        sentence.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '*' || c == '-'))
    {
        let token = raw.trim_matches('-');
        if token.is_empty() {
            continue;
        }
        let denied = if let Some(rest) = token.strip_prefix("mcp__") {
            if rest.is_empty() {
                continue;
            }
            Some(policy.is_denied(&token.replace('*', "x")))
        } else if is_snake(token) && policy.is_t3_tool(token) {
            Some(policy.short_denied(token))
        } else if CLAUDE_TOOLS.contains(&token) {
            Some(policy.is_denied(token))
        } else {
            None
        };
        match denied {
            Some(true) => r.denied = true,
            Some(false) => r.available = true,
            None => {}
        }
    }
    r
}

fn is_snake(token: &str) -> bool {
    let first = token.as_bytes()[0];
    first.is_ascii_lowercase()
        && token.contains('_')
        && !token.starts_with('_')
        && !token.ends_with('_')
        && token
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'*')
}

/// True when the sentence is about a T3 feature whose tools are all denied.
fn topic_gone(policy: &Policy, sentence: &str) -> bool {
    let lower = sentence.to_ascii_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let joined = format!(" {} ", words.join(" "));
    TOPICS.iter().any(|(names, tools)| {
        let mentioned = names.iter().any(|n| {
            if n.contains(' ') {
                joined.contains(&format!(" {n} "))
            } else if *n == "delegat" || *n == "schedul" {
                words.iter().any(|w| w.starts_with(n))
            } else {
                words.iter().any(|w| w == n)
            }
        });
        mentioned && tools.iter().all(|t| policy.short_denied(t))
    })
}

/// Splits prose into sentences at `. `, `? ` or `! ` followed by a capital,
/// backtick, quote or parenthesis, never inside a `code` span.
fn sentences(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    let mut in_code = false;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'`' => in_code = !in_code,
            b'.' | b'?' | b'!' if !in_code => {
                let next = bytes.get(i + 1).copied();
                let after = bytes.get(i + 2).copied();
                if next == Some(b' ')
                    && after.is_some_and(|c| {
                        c.is_ascii_uppercase() || matches!(c, b'`' | b'"' | b'(' | b'<')
                    })
                {
                    out.push(&text[start..=i]);
                    start = i + 2;
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// `- `, `* ` or `12. ` at the start of a line.
fn list_prefix(line: &str) -> usize {
    let trimmed = line.trim_start();
    let indent = line.len() - trimmed.len();
    if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
        return indent + 2;
    }
    let digits = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0 && trimmed[digits..].starts_with(". ") {
        return indent + digits + 2;
    }
    0
}

enum Kind {
    Blank,
    Heading(usize),
    Open(String),
    Close(String),
    Content,
}

fn kind(line: &str) -> Kind {
    let t = line.trim();
    if t.is_empty() {
        return Kind::Blank;
    }
    let hashes = t.bytes().take_while(|&b| b == b'#').count();
    if hashes > 0 && t[hashes..].starts_with(' ') {
        return Kind::Heading(hashes);
    }
    let is_tag = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    };
    if let Some(name) = t.strip_prefix("</").and_then(|s| s.strip_suffix('>')) {
        if is_tag(name) {
            return Kind::Close(name.to_string());
        }
    } else if let Some(name) = t.strip_prefix('<').and_then(|s| s.strip_suffix('>')) {
        if is_tag(name) {
            return Kind::Open(name.to_string());
        }
    }
    Kind::Content
}

/// Filters one content line. Returns None when the whole line goes, and
/// records what was removed in `dropped`.
fn filter_line(policy: &Policy, line: &str, dropped: &mut Vec<String>) -> Option<String> {
    let body_start = list_prefix(line);
    let (prefix, body) = line.split_at(body_start);
    let parts = sentences(body);
    if parts.is_empty() {
        return Some(line.to_string());
    }
    let scored: Vec<(&str, Refs)> = parts.iter().map(|s| (*s, refs(policy, s))).collect();
    let first = &scored[0].1;
    let any_denied = scored.iter().any(|(_, r)| r.denied);
    let any_available = scored.iter().any(|(_, r)| r.available);
    let drop_line = first.denied
        || (any_denied && !any_available)
        || (!first.available && topic_gone(policy, scored[0].0));
    if drop_line {
        dropped.push(summary(line));
        return None;
    }
    if !any_denied {
        return Some(line.to_string());
    }
    let mut kept = Vec::new();
    let mut after_drop = false;
    for (sentence, r) in &scored {
        if r.denied || (after_drop && !r.available) {
            dropped.push(summary(sentence));
            after_drop = true;
        } else {
            kept.push(*sentence);
            after_drop = false;
        }
    }
    if kept.is_empty() {
        return None;
    }
    Some(format!("{prefix}{}", kept.join(" ")))
}

fn summary(text: &str) -> String {
    let t = text.trim();
    match t.char_indices().nth(70) {
        Some((i, _)) => format!("{}…", &t[..i]),
        None => t.to_string(),
    }
}

/// Returns the filtered text and a description of each removed piece.
pub fn filter(policy: &Policy, text: &str) -> (String, Vec<String>) {
    let mut dropped = Vec::new();
    // Pass 1: filter content lines.
    let mut lines: Vec<(Kind, Option<String>)> = Vec::new();
    for raw in text.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        let k = kind(line);
        let out = match k {
            Kind::Content => filter_line(policy, line, &mut dropped),
            _ => Some(line.to_string()),
        };
        lines.push((k, out));
    }
    // Pass 2: remove tag blocks and headings that kept no content.
    let has_content = |range: &[(Kind, Option<String>)]| {
        range
            .iter()
            .any(|(k, o)| matches!(k, Kind::Content) && o.is_some())
    };
    let n = lines.len();
    for i in 0..n {
        match &lines[i].0 {
            Kind::Open(name) => {
                let name = name.clone();
                let end = (i + 1..n).find(|&j| matches!(&lines[j].0, Kind::Close(c) if *c == name));
                if let Some(end) = end {
                    if !has_content(&lines[i + 1..end]) {
                        dropped.push(format!("<{name}> block"));
                        for line in &mut lines[i..=end] {
                            line.1 = None;
                        }
                    }
                }
            }
            Kind::Heading(level) => {
                let level = *level;
                let end = (i + 1..n)
                    .find(|&j| matches!(lines[j].0, Kind::Heading(l) if l <= level))
                    .unwrap_or(n);
                if !has_content(&lines[i + 1..end]) && lines[i].1.is_some() {
                    dropped.push(summary(lines[i].1.as_deref().unwrap_or_default()));
                    lines[i].1 = None;
                }
            }
            _ => {}
        }
    }
    if dropped.is_empty() {
        return (text.to_string(), dropped);
    }
    // Pass 3: join, collapsing blank runs left by removals to one blank line.
    let mut out = String::with_capacity(text.len());
    let mut blanks = 0;
    let mut first = true;
    for (k, line) in lines {
        let Some(line) = line else { continue };
        if matches!(k, Kind::Blank) {
            blanks += 1;
            if blanks > 1 {
                continue;
            }
        } else {
            blanks = 0;
        }
        if !first {
            out.push('\n');
        }
        out.push_str(&line);
        first = false;
    }
    if text.ends_with('\n') && !out.ends_with('\n') {
        out.push('\n');
    }
    (out, dropped)
}

/// `*` matches any run of characters; everything else matches itself.
pub fn glob(pattern: &str, text: &str) -> bool {
    let (p, t) = (pattern.as_bytes(), text.as_bytes());
    let (mut pi, mut ti) = (0, 0);
    let (mut star, mut mark) = (None, 0);
    while ti < t.len() {
        if pi < p.len() && p[pi] == b'*' {
            star = Some(pi);
            pi += 1;
            mark = ti;
        } else if pi < p.len() && p[pi] == t[ti] {
            pi += 1;
            ti += 1;
        } else if let Some(s) = star {
            pi = s + 1;
            mark += 1;
            ti = mark;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

/// Removes repeats, keeping the first occurrence.
pub fn dedup(items: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(items.len());
    for item in items {
        if !out.contains(&item) {
            out.push(item);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::t3::group;

    /// T3 Code 0.1.14 nightly's append text, from a captured request.
    const T3: &str = include_str!("../tests/fixtures/t3-append.txt");

    /// The same text with the parts T3 adds only in some sessions: the agent
    /// feedback line, the folder list of a multi-folder project and the device
    /// section. Put together the way T3 0.1.14 builds the append.
    const T3_OPTIONAL: &str = include_str!("../tests/fixtures/t3-append-optional.txt");

    /// The groups in a typical setup: every T3 feature except previews, HTML
    /// views, background waits, `send_to_user` and feedback.
    const USER_GROUPS: &[&str] = &[
        "orchestration",
        "threads",
        "projects",
        "theme",
        "environment",
        "worktrees",
        "devices",
        "schedule",
        "secrets",
        "pull-requests",
        "issues",
        "ci",
        "attachments",
        "pending",
    ];

    fn patterns(groups: &[&str]) -> Vec<String> {
        groups
            .iter()
            .flat_map(|g| group(g).unwrap_or_else(|| panic!("unknown group {g}")))
            .map(|p| p.to_string())
            .collect()
    }

    /// The deny list in ~/.claude/settings.json, plus disableWorkflows, plus
    /// USER_GROUPS from `--trim-deny`.
    fn user_policy() -> Policy {
        let mut deny: Vec<String> = [
            "PowerShell",
            "SendFeedback",
            "ScheduleWakeup",
            "ReportFindings",
            "ListAgents",
            "NotebookEdit",
            "Cron*",
            "RemoteTrigger",
            "PushNotification",
            "DesignSync",
            "EnterPlanMode",
            "ExitPlanMode",
            "AskUserQuestion",
            "Agent(claude-code-guide)",
            "Agent(statusline-setup)",
            "Agent(Plan)",
            "Workflow",
        ]
        .map(String::from)
        .to_vec();
        deny.extend(patterns(USER_GROUPS));
        Policy::new(deny)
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

    const DENIED_TOPICS: &[&str] = &[
        "pull_request_linking",
        "link_pull_request",
        "link_issue",
        "watch_pull_request",
        "delegate_task",
        "orchestrator_capabilities",
        "task_cancel",
        "task_status",
        "t3_thread_",
        "create_threads",
        "t3_environment_link",
        "t3_mcp_server_update",
        "request_secret",
        "schedule_task",
        "A native type on another provider",
        "Workflow only when asked",
        "mention a thread by its",
        "Fix small review findings",
        "Start no replacement",
        "Adding or changing an MCP server",
    ];
    const KEPT: &[&str] = &[
        "<runtime_info>",
        "## T3 Code orchestration",
        "Ordinary coding tasks need no T3 tools.",
        "use your native tool",
        "Claude `Agent`",
        "As a subagent or child, do the work yourself.",
        "T3 tools may load late.",
        "### Visuals and preview",
        "`html_render`",
        "Never use `preview_*` unasked",
        "Close a tab you opened",
        "### Background work you wait on",
        "`t3_background_wait`",
        "Do not mark work you leave running",
        "load one with ToolSearch",
        "### Text the user must read mid-turn",
        "`send_to_user`",
    ];

    #[test]
    fn user_deny_list_on_real_text() {
        let (out, dropped) = filter(&user_policy(), T3);
        assert_lacks(&out, DENIED_TOPICS);
        assert_has(&out, KEPT);
        assert!(dropped.iter().any(|d| d == "<pull_request_linking> block"));
        assert!(!out.contains("\n\n\n"));
    }

    #[test]
    fn nothing_denied_changes_nothing() {
        for text in [T3, T3_OPTIONAL] {
            let (out, dropped) = filter(&Policy::new(vec![]), text);
            assert!(dropped.is_empty());
            assert_eq!(out, text);
        }
    }

    #[test]
    fn optional_sections_go_with_their_tools() {
        let mut deny = user_policy().patterns;
        deny.extend(patterns(&["feedback"]));
        let (out, _) = filter(&Policy::new(deny), T3_OPTIONAL);
        assert_lacks(&out, DENIED_TOPICS);
        assert_lacks(
            &out,
            &[
                "t3_feedback",
                "## T3 Code devices",
                "device_",
                "agent-device",
                "simctl",
            ],
        );
        assert_has(&out, KEPT);
        assert_has(
            &out,
            &[
                "<workspace_folders>",
                "- docs (folder): /work/docs",
                "</workspace_folders>",
            ],
        );
        assert!(!out.contains("\n\n\n"));

        let (out, _) = filter(&Policy::new(patterns(&["feedback"])), T3_OPTIONAL);
        assert_lacks(&out, &["t3_feedback"]);
        assert_has(
            &out,
            &[
                "## T3 Code devices",
                "`device_screenshot`",
                "<pull_request_linking>",
            ],
        );

        let (out, _) = filter(&Policy::new(patterns(&["devices"])), T3_OPTIONAL);
        assert_lacks(
            &out,
            &["## T3 Code devices", "device_", "agent-device", "simctl"],
        );
        assert_has(
            &out,
            &["`t3_feedback` reports are wanted", "<workspace_folders>"],
        );
    }

    #[test]
    fn survives_rewording_and_reordering() {
        // Reworded sentences, swapped bullets, a renamed heading, new sentences.
        let changed = T3
            .replace("Link each PR you create, take over, or push to:", "Always link every PR you open or push via")
            .replace("## T3 Code orchestration", "## Working in T3 Code")
            .replace("Ordinary coding tasks need no T3 tools.", "Most coding work needs no T3 tools at all.")
            .replace(
                "- As a subagent or child, do the work yourself.",
                "- Prefer `t3_thread_search` to find old threads. Ask first.\n- As a subagent or child, do the work yourself.",
            )
            .replace("### Visuals and preview", "### Charts, visuals and previews");
        let (out, _) = filter(&user_policy(), &changed);
        assert_lacks(&out, DENIED_TOPICS);
        assert_lacks(
            &out,
            &["t3_thread_search", "Ask first.", "Always link every PR"],
        );
        assert_has(
            &out,
            &[
                "## Working in T3 Code",
                "### Charts, visuals and previews",
                "`html_render`",
                "`send_to_user`",
                "Claude `Agent`",
            ],
        );
    }

    #[test]
    fn denying_more_groups_removes_their_sections() {
        let mut deny = patterns(&["html", "preview"]);
        deny.extend(user_policy().patterns);
        let (out, _) = filter(&Policy::new(deny), T3);
        assert_lacks(&out, &["Visuals and preview", "html_render", "preview_*"]);
        assert_has(&out, &["### Background work you wait on", "`send_to_user`"]);

        let (out, _) = filter(&Policy::new(patterns(&["t3"])), T3);
        assert_lacks(
            &out,
            &[
                "T3 tools may load late",
                "Ordinary coding tasks",
                "send_to_user",
                "html_render",
                "t3_background_wait",
                "t3_mcp_server_update",
            ],
        );
        assert_has(&out, &["<runtime_info>", "Claude `Agent`"]);
    }

    #[test]
    fn sentences_ignore_periods_in_code() {
        let s = sentences("Run `a. B` now. Then `x`. Done");
        assert_eq!(s, ["Run `a. B` now.", "Then `x`.", "Done"]);
    }

    #[test]
    fn glob_matches_like_deny_rules() {
        assert!(glob("mcp__t3-code__*issue*", "mcp__t3-code__link_issue"));
        assert!(glob("Cron*", "CronCreate"));
        assert!(!glob("mcp__t3-code__ci_*", "mcp__t3-code__html_render"));
        assert!(!glob(
            "mcp__t3-code__t3_workflow_*",
            "mcp__t3-code__t3_workflow"
        ));
        assert!(glob(
            "mcp__t3-code__t3_workflow*",
            "mcp__t3-code__t3_workflow"
        ));
    }
}
