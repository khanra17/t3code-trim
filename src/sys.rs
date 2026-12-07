//! Process and file helpers shared by the wrappers.

use std::env;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

pub fn home() -> Option<PathBuf> {
    env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// Serializes a rewritten JSON-RPC message, keeping the original line ending.
pub fn json_line(msg: &serde_json::Value, original: &[u8]) -> Option<Vec<u8>> {
    let mut bytes = serde_json::to_vec(msg).ok()?;
    if original.ends_with(b"\r\n") {
        bytes.extend_from_slice(b"\r\n");
    } else if original.ends_with(b"\n") {
        bytes.push(b'\n');
    }
    Some(bytes)
}

/// Appends what a rewrite removed to the log file, if one is set.
pub fn log_removed(
    path: Option<&Path>,
    what: &str,
    before: usize,
    after: usize,
    dropped: &[String],
) {
    let Some(path) = path else { return };
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let _ = writeln!(
        file,
        "{secs} {what} {before} -> {after} bytes, removed {}:",
        dropped.len()
    );
    for d in dropped {
        let _ = writeln!(file, "  - {d}");
    }
}

/// Puts this process in a job that kills everything in it when the last handle
/// closes, so the harness and its children never outlive the wrapper if T3
/// terminates it. Nested jobs work on Windows 8 and later. Does nothing
/// elsewhere.
pub fn kill_children_with_me() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        };
        use windows_sys::Win32::System::Threading::GetCurrentProcess;

        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        // The handle is intentionally leaked: it closes when this process exits.
        AssignProcessToJobObject(job, GetCurrentProcess());
    }
}
