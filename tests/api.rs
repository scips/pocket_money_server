//! HTTP contract tests: the same routes run against the in-memory backend, so
//! no database or network is required (AGENTS.md §12).

#[path = "api/allowance.rs"]
mod allowance;
#[path = "api/auth.rs"]
mod auth;
#[path = "api/chore.rs"]
mod chore;
#[path = "api/common.rs"]
mod common;
#[path = "api/system.rs"]
mod system;
