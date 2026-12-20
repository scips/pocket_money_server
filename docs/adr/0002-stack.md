# ADR-0002: Rust / Axum / PostgreSQL stack

- Status: locked
- Date: 2026-12-20

## Context

The server must be a small, dependable, long-running service with strong typing
around money and JWT claims. The maintainer chose Rust and PostgreSQL; a typed
async HTTP framework and a mature SQL toolkit fit that choice.

## Decision

Rust 1.100.1 (edition 2021), Axum 0.8 on Tokio 1, PostgreSQL 16 via sqlx 0.8
(runtime queries), jsonwebtoken 9, Argon2id 0.5. Versions pinned in
`rust-toolchain.toml`, `Cargo.toml`, and `Cargo.lock`.

## Consequences

Fast, memory-safe service with compile-time checked domain types; slower compile
times and a larger learning curve than the client's TypeScript. Runtime SQL
queries avoid requiring a live database at build time.

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · delivery:
[TASKS.md](../../TASKS.md) G1.
