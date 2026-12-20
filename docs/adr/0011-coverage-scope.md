# ADR-0011: Coverage scope

- Status: locked
- Date: 2026-12-20

## Context

ADR-0006 locks ≥80% line coverage. PostgreSQL adapter methods, environment
parsing, and `main.rs` startup wiring cannot be exercised by deterministic unit
tests without a live database, yet they are straightforward to verify with an
integration test against a real PostgreSQL service (which CI provides).

## Decision

`cargo llvm-cov --all-targets` measures all unit-testable code. The
`infrastructure/postgres/`, `config/`, `main.rs`, `bin/`, and `tests/postgres.rs` files
are excluded from the coverage denominator via `--ignore-filename-regex`.
Those paths are covered by `tests/postgres.rs`, whose tests are `#[ignore]`d
locally and run in CI with `DATABASE_URL` against the Postgres service. Domain
branch coverage remains ≥95%.

## Consequences

The reported percentage reflects code exercised by fast, deterministic tests;
DB behaviour is verified separately rather than inflating the number with
untested adapter lines. A new adapter MUST come with a DB integration test.

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · delivery:
[TASKS.md](../../TASKS.md) G3/G5.
