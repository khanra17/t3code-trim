//! Shared code for the T3 Code wrappers in this repository:
//! - `t3code-claude-trim` (src/bin/t3code-claude-trim.rs) for Claude Code;
//! - `agy` (src/bin/agy) for Antigravity.
//!
//! Both remove the T3 tools you deny and T3's instructions about them, so the
//! catalog of T3 tools and groups (t3.rs) and the instruction filter (filter.rs)
//! live here.

pub mod filter;
pub mod sys;
pub mod t3;
