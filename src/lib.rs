//! Shared code for the T3 Code wrappers in this repository:
//! - `t3code-claude-trim` (src/bin/t3code-claude-trim) for Claude Code;
//! - `t3code-agy-trim` (src/bin/t3code-agy-trim), whose executable is `agy`,
//!   for Antigravity.
//!
//! Both remove the T3 tools you deny and T3's instructions about them, so the
//! catalog of T3 tools and groups (t3.rs), the instruction filter (filter.rs)
//! and process helpers (sys.rs) live here.

pub mod filter;
pub mod sys;
pub mod t3;
