//! Authoritative REST backend for the `pocket_money` family allowance/chore app.
//!
//! Layer direction is strictly one-way: `interface → application → domain ←
//! infrastructure`, with `config` and `shared` as leaves (ADR-0001). The domain
//! is pure: entities, value objects, and repository traits only.

#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]
#![forbid(unsafe_code)]

pub mod application;
pub mod config;
pub mod domain;
pub mod infrastructure;
pub mod interface;
pub mod shared;
