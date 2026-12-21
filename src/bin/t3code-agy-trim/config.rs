//! Options from `t3code-agy-trim.json` next to the executable (or the file in
//! T3CODE_AGY_TRIM_CONFIG), overridden by T3CODE_AGY_TRIM_* variables. T3 Code
//! has no launch arguments for Antigravity, so this file takes their place: its
//! keys are t3code-claude-trim's `--trim-*` options without the prefix, plus
//! the Antigravity-only ones.

use std::env;
use std::path::PathBuf;

use serde_json::Value;
use t3code_trim::t3::Trim;

use crate::{ENV, NAME};

#[derive(Default)]
pub struct Config {
    /// The deny and keep lists, expanded from groups and tool names.
    pub trim: Trim,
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
    let mut trim = Trim::default();
    for item in list("deny").into_iter().chain(var("DENY")) {
        trim.deny(&item);
    }
    for item in list("keep").into_iter().chain(var("KEEP")) {
        trim.keep(&item);
    }
    Config {
        trim,
        target: var("TARGET")
            .or_else(|| string("target"))
            .map(PathBuf::from),
        log: var("LOG").or_else(|| string("log")).map(PathBuf::from),
        disable: var("DISABLE").map_or_else(|| flag("disable", false), |v| v == "1"),
        agent: var("AGENT").or_else(|| string("agent")),
        link_agents: flag("linkAgents", true),
        t3_mcp_in_agent: flag("t3McpInAgent", true),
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
            "deny": "devices,link_issue",
            "keep": ["device_list"],
            "acpArgs": ["--x", "1"],
        });
        let c = from_json(&json, |_| None);
        assert_eq!(c.agent.as_deref(), Some("antigravity"));
        assert_eq!(
            c.trim.deny,
            ["mcp__t3-code__device_*", "mcp__t3-code__link_issue"]
        );
        assert_eq!(c.trim.keep, ["mcp__t3-code__device_list"]);
        assert_eq!(c.acp_args, ["--x", "1"]);
        assert!(c.link_agents && c.t3_mcp_in_agent && !c.disable);
        assert!(c.target.is_none() && c.log.is_none());
    }

    #[test]
    fn environment_overrides_and_adds() {
        let json = serde_json::json!({ "agent": "a", "deny": ["devices"], "disable": true });
        let c = from_json(&json, |name| match name {
            "AGENT" => Some("b".into()),
            "DENY" => Some("devices,issues".into()),
            "KEEP" => Some("read_issue".into()),
            "DISABLE" => Some("0".into()),
            _ => None,
        });
        assert_eq!(c.agent.as_deref(), Some("b"));
        assert_eq!(
            c.trim.deny,
            ["mcp__t3-code__device_*", "mcp__t3-code__*issue*"]
        );
        assert_eq!(c.trim.keep, ["mcp__t3-code__read_issue"]);
        assert!(!c.disable);
    }
}
