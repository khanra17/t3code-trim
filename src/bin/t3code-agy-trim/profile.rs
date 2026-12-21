//! T3 Code runs agy with a private GEMINI_HOME (`--gemini-dir <profile>`). These
//! helpers find the agy T3 Code would run and prepare that profile for a custom
//! agent.

use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use t3code_trim::sys;
use t3code_trim::t3::Trim;

use crate::{acp, mcp, read_json};

pub fn flag_value(args: &[OsString], flag: &str) -> Option<OsString> {
    let prefix = format!("{flag}=");
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let s = a.to_string_lossy();
        if s == flag {
            return it.next().cloned();
        }
        if let Some(v) = s.strip_prefix(&prefix) {
            return Some(v.into());
        }
    }
    None
}

/// Links `<profile>/config/agents` to ~/.gemini/config/agents. T3 links only
/// skills into its profile, and agy silently runs the stock agent when `--agent`
/// names an agent it can't find.
pub fn link_agents(gemini_dir: &Path) {
    let link = gemini_dir.join("config").join("agents");
    if fs::symlink_metadata(&link).is_ok() {
        return;
    }
    let Some(source) = sys::home().map(|h| h.join(".gemini").join("config").join("agents")) else {
        return;
    };
    if !source.is_dir() || fs::create_dir_all(gemini_dir.join("config")).is_err() {
        return;
    }
    // A junction needs no privileges; mklink wants backslashes and quoted paths.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::{Command, Stdio};
        let win = |p: &Path| p.to_string_lossy().replace('/', "\\");
        let _ = Command::new("cmd")
            .raw_arg(format!(
                "/D /C mklink /J \"{}\" \"{}\"",
                win(&link),
                win(&source)
            ))
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(unix)]
    let _ = std::os::unix::fs::symlink(&source, &link);
}

/// Writes `<profile>/config/mcp_config.json`: your ~/.gemini/config/mcp_config.json
/// without the third-party servers and tools `trim` denies, plus, with `t3`, T3's
/// server, started through this executable (see `mcp::bridge`). It holds no
/// secrets of T3's: the bridge reads the thread's endpoint and token from the
/// environment T3 gives agy. T3 stops refreshing a profile file once it changes,
/// so this runs at every launch. It's the only place agy reads servers from in T3.
pub fn write_mcp_config(gemini_dir: &Path, t3: bool, trim: &Trim) -> bool {
    let Ok(me) = env::current_exe() else {
        return false;
    };
    let source = sys::home().map(|h| h.join(".gemini").join("config").join("mcp_config.json"));
    let config = mcp_config(source.and_then(|p| read_json(&p)), &me, t3, trim);
    let dir = gemini_dir.join("config");
    let path = dir.join("mcp_config.json");
    let Ok(text) = serde_json::to_string_pretty(&config) else {
        return false;
    };
    if fs::read_to_string(&path).is_ok_and(|current| current == text) {
        return true;
    }
    let tmp = dir.join(format!(
        "mcp_config.json.{}-{}",
        crate::NAME,
        std::process::id()
    ));
    fs::create_dir_all(&dir).is_ok()
        && fs::write(&tmp, &text).is_ok()
        && fs::rename(&tmp, &path).is_ok()
}

fn mcp_config(source: Option<Value>, me: &Path, t3: bool, trim: &Trim) -> Value {
    let mut config = source
        .filter(Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}));
    if !config.get("mcpServers").is_some_and(Value::is_object) {
        config["mcpServers"] = serde_json::json!({});
    }
    if let Some(servers) = config["mcpServers"].as_object_mut() {
        // One with `disabled: true` would still be named in the prompt.
        servers.retain(|name, _| !trim.denies_server(name));
        for (server, tool) in trim.denied_server_tools() {
            let Some(server) = servers.get_mut(server).filter(|s| s.is_object()) else {
                continue;
            };
            if !server.get("disabledTools").is_some_and(Value::is_array) {
                server["disabledTools"] = serde_json::json!([]);
            }
            if let Some(tools) = server["disabledTools"].as_array_mut() {
                if !tools.iter().any(|t| t == tool) {
                    tools.push(tool.into());
                }
            }
        }
    }
    if t3 {
        config["mcpServers"][acp::T3_SERVER] = serde_json::json!({
            "command": me.to_string_lossy(),
            "args": [mcp::FLAG, mcp::BRIDGE_FLAG],
            "eager": true
        });
    }
    config
}

/// The first `agy` on PATH other than this wrapper. T3 Code prefers one over
/// its managed runtime, and it updates itself (`agy update`).
pub fn path_agy() -> Option<PathBuf> {
    let me = env::current_exe().and_then(fs::canonicalize).ok();
    first_agy(&env::var_os("PATH")?, me.as_deref())
}

fn first_agy(path: &std::ffi::OsStr, me: Option<&Path>) -> Option<PathBuf> {
    let name = if cfg!(windows) { "agy.exe" } else { "agy" };
    env::split_paths(path)
        .map(|dir| dir.join(name))
        .filter(|p| p.is_file())
        .find(|p| fs::canonicalize(p).ok().as_deref() != me)
}

/// T3 Code's managed runtime: `<T3CODE_HOME>/tools/antigravity-acp/<platform>/active.json`
/// names the release directory, whose `.install-complete.json` names the executable.
pub fn t3_managed_agy() -> Option<PathBuf> {
    let t3 = env::var_os("T3CODE_HOME")
        .map(PathBuf::from)
        .or_else(|| sys::home().map(|h| h.join(".t3")))?;
    let os = match env::consts::OS {
        "windows" => "win32",
        "macos" => "darwin",
        other => other,
    };
    let arch = match env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    let base = t3
        .join("tools")
        .join("antigravity-acp")
        .join(format!("{os}-{arch}"));
    let release = read_json(&base.join("active.json"))?
        .get("releaseId")?
        .as_str()?
        .to_string();
    let dir = base.join("versions").join(release);
    let name = read_json(&dir.join(".install-complete.json"))?
        .pointer("/executable/name")?
        .as_str()?
        .to_string();
    Some(dir.join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_lookup_skips_this_wrapper() {
        let name = if cfg!(windows) { "agy.exe" } else { "agy" };
        let root = env::temp_dir().join(format!("t3code-agy-trim-test-{}", std::process::id()));
        let (mine, real, empty) = (root.join("mine"), root.join("real"), root.join("empty"));
        for dir in [&mine, &real, &empty] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::write(mine.join(name), "").unwrap();
        fs::write(real.join(name), "").unwrap();
        let path = env::join_paths([&empty, &mine, &real]).unwrap();
        let me = fs::canonicalize(mine.join(name)).unwrap();
        assert_eq!(first_agy(&path, Some(&me)), Some(real.join(name)));
        assert_eq!(first_agy(&path, None), Some(mine.join(name)));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn denied_servers_stay_out_of_the_profile() {
        let source = serde_json::json!({
            "mcpServers": {
                "a": { "command": "a" },
                "b": { "command": "b", "disabledTools": ["x"] }
            },
            "other": 1
        });
        let config = |t3: bool, deny: &str, keep: &str| {
            let mut trim = Trim::default();
            trim.deny(deny);
            trim.keep(keep);
            mcp_config(Some(source.clone()), Path::new("/agy"), t3, &trim)
        };
        let names = |c: &Value| -> Vec<String> {
            let servers = c["mcpServers"].as_object().unwrap();
            servers.keys().cloned().collect()
        };
        assert_eq!(config(false, "t3", ""), source);
        assert_eq!(names(&config(true, "t3", "")), ["a", "b", "t3-code"]);
        assert_eq!(names(&config(true, "t3,mcp__a", "")), ["b", "t3-code"]);
        assert_eq!(names(&config(true, "t3,third-party", "")), ["t3-code"]);
        assert_eq!(names(&config(false, "third-party", "mcp__a")), ["a"]);
        assert_eq!(config(true, "third-party", "")["other"], 1);

        let tools = config(false, "mcp__a__y,mcp__b__x,mcp__b__y,mcp__c__z", "");
        assert_eq!(names(&tools), ["a", "b"]);
        assert_eq!(
            tools["mcpServers"]["a"]["disabledTools"],
            serde_json::json!(["y"])
        );
        assert_eq!(
            tools["mcpServers"]["b"]["disabledTools"],
            serde_json::json!(["x", "y"])
        );
    }

    #[test]
    fn flag_values_in_both_forms() {
        let args: Vec<OsString> = ["acp", "--gemini-dir", "/p", "--app-data-dir=x"]
            .map(OsString::from)
            .to_vec();
        assert_eq!(flag_value(&args, "--gemini-dir"), Some("/p".into()));
        assert_eq!(flag_value(&args, "--app-data-dir"), Some("x".into()));
        assert_eq!(flag_value(&args, "--agent"), None);
    }
}
