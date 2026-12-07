//! Options from `t3code-agy-trim.json` next to the executable (or the file in
//! T3CODE_AGY_TRIM_CONFIG), overridden by T3CODE_AGY_TRIM_* variables. T3 Code
//! has no launch arguments for Antigravity, so this file takes their place: its
//! keys are t3code-claude-trim's `--trim-*` options without the prefix, plus
//! the Antigravity-only ones.

use std::env;
use std::path::PathBuf;

use serde_json::Value;
use t3code_trim::{filter, t3};

use crate::{ENV, NAME};

#[derive(Default)]
pub struct Config {
    /// Deny patterns, expanded from groups and tool names.
    pub deny: Vec<String>,
    /// The real agy. None: agy on PATH, else T3 Code's managed runtime, the
    /// order T3 Code itself uses.
    pub target: Option<PathBuf>,
    /// File to append what each rewrite removed to.
    pub log: Option<PathBuf>,
    pub disable: bool,
    /// Custom agent for `agy acp`. None: Antigravity's built-in agent.
    pub agent: Option<String>,
    pub link_agents: bool,
    pub t3_mcp_in_agent: bool,
    pub workspace_hint: bool,
    pub acp_args: Vec<String>,
}

pub fn load() -> Config {
    let path = env::var_os(format!("{ENV}CONFIG"))
        .map(PathBuf::from)
        .or_else(|| {
            env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(|d| d.join(format!("{NAME}.json"))))
        });
    let json = path
        .and_then(|p| crate::read_json(&p))
        .unwrap_or(Value::Null);
    from_json(&json, |name| {
        env::var(format!("{ENV}{name}"))
            .ok()
            .filter(|s| !s.is_empty())
    })
}

/// `var` reads a T3CODE_AGY_TRIM_* variable by its suffix.
fn from_json(json: &Value, var: impl Fn(&str) -> Option<String>) -> Config {
    let string = |key: &str| {
        json.get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(String::from)
    };
    let list = |key: &str| -> Vec<String> {
        match json.get(key) {
            Some(Value::String(s)) => vec![s.clone()],
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect(),
            _ => Vec::new(),
        }
    };
    let flag = |key: &str, default: bool| json.get(key).and_then(Value::as_bool).unwrap_or(default);
    let mut deny = Vec::new();
    for item in list("deny").into_iter().chain(var("DENY")) {
        t3::expand_deny(&item, &mut deny);
    }
    Config {
        deny: filter::dedup(deny),
        target: var("TARGET")
            .or_else(|| string("target"))
            .map(PathBuf::from),
        log: var("LOG").or_else(|| string("log")).map(PathBuf::from),
        disable: var("DISABLE").map_or_else(|| flag("disable", false), |v| v == "1"),
        agent: var("AGENT").or_else(|| string("agent")),
        link_agents: flag("linkAgents", true),
        t3_mcp_in_agent: flag("t3McpInAgent", true),
        workspace_hint: flag("workspaceHint", false),
        acp_args: list("acpArgs"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_values_and_defaults() {
        let json = serde_json::json!({
            "agent": "antigravity",
            "deny": "ci,link_issue",
            "acpArgs": ["--x", "1"],
        });
        let c = from_json(&json, |_| None);
        assert_eq!(c.agent.as_deref(), Some("antigravity"));
        assert_eq!(c.deny, ["mcp__t3-code__ci_*", "mcp__t3-code__link_issue"]);
        assert_eq!(c.acp_args, ["--x", "1"]);
        assert!(c.link_agents && c.t3_mcp_in_agent && !c.workspace_hint && !c.disable);
        assert!(c.target.is_none() && c.log.is_none());
    }

    #[test]
    fn environment_overrides_and_adds() {
        let json = serde_json::json!({ "agent": "a", "deny": ["ci"], "disable": true });
        let c = from_json(&json, |name| match name {
            "AGENT" => Some("b".into()),
            "DENY" => Some("ci,issues".into()),
            "DISABLE" => Some("0".into()),
            _ => None,
        });
        assert_eq!(c.agent.as_deref(), Some("b"));
        assert_eq!(c.deny, ["mcp__t3-code__ci_*", "mcp__t3-code__*issue*"]);
        assert!(!c.disable);
    }
}
