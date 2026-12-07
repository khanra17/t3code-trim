//! Options from `agy-trim.json` next to the executable (or $AGYTRIM_CONFIG),
//! overridden by $AGYTRIM_* variables. T3 Code has no launch-arguments setting
//! for Antigravity, so this file takes their place.

use std::env;
use std::path::PathBuf;

use serde_json::Value;
use t3code_trim::{filter, t3};

#[derive(Default)]
pub struct Config {
    /// The real agy. None: T3 Code's managed runtime.
    pub target: Option<PathBuf>,
    /// Custom agent for `agy acp`. None: Antigravity's stock agent.
    pub agent: Option<String>,
    /// Deny patterns, expanded from groups and tool names.
    pub deny: Vec<String>,
    pub acp_args: Vec<String>,
    /// File to append what each rewrite removed to.
    pub log: Option<PathBuf>,
    pub link_agents: bool,
    pub t3_mcp: bool,
    pub workspace_hint: bool,
}

pub fn load() -> Config {
    let path = env::var_os("AGYTRIM_CONFIG")
        .map(PathBuf::from)
        .or_else(|| {
            env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(|d| d.join("agy-trim.json")))
        });
    let json = path
        .and_then(|p| crate::read_json(&p))
        .unwrap_or(Value::Null);
    from_json(&json, |name| env::var(name).ok().filter(|s| !s.is_empty()))
}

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
    for item in list("trimDeny").into_iter().chain(var("AGYTRIM_DENY")) {
        t3::expand_deny(&item, &mut deny);
    }
    Config {
        target: var("AGYTRIM_TARGET")
            .or_else(|| string("target"))
            .map(PathBuf::from),
        agent: var("AGYTRIM_AGENT").or_else(|| string("agent")),
        deny: filter::dedup(deny),
        acp_args: list("acpArgs"),
        log: var("AGYTRIM_LOG")
            .or_else(|| string("log"))
            .map(PathBuf::from),
        link_agents: flag("linkAgents", true),
        t3_mcp: flag("t3McpInAgent", true),
        workspace_hint: flag("workspaceHint", false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_values_and_defaults() {
        let json = serde_json::json!({
            "agent": "antigravity",
            "trimDeny": "ci,link_issue",
            "acpArgs": ["--x", "1"],
        });
        let c = from_json(&json, |_| None);
        assert_eq!(c.agent.as_deref(), Some("antigravity"));
        assert_eq!(c.deny, ["mcp__t3-code__ci_*", "mcp__t3-code__link_issue"]);
        assert_eq!(c.acp_args, ["--x", "1"]);
        assert!(c.link_agents && c.t3_mcp && !c.workspace_hint);
        assert!(c.target.is_none() && c.log.is_none());
    }

    #[test]
    fn environment_overrides_and_adds() {
        let json = serde_json::json!({ "agent": "a", "trimDeny": ["ci"] });
        let c = from_json(&json, |name| match name {
            "AGYTRIM_AGENT" => Some("b".into()),
            "AGYTRIM_DENY" => Some("ci,issues".into()),
            _ => None,
        });
        assert_eq!(c.agent.as_deref(), Some("b"));
        assert_eq!(c.deny, ["mcp__t3-code__ci_*", "mcp__t3-code__*issue*"]);
    }
}
