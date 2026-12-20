# ADR-0006: Quality policy

- Status: locked
- Date: 2026-12-20

## Context

Money and auth bugs are costly, and the domain rules (accrual, payouts, status
graph) are pure and easy to test exhaustively.

## Decision

Red → green → refactor, test-first, in one PR. `rustfmt` default style,
`clippy -D warnings`, warning-free rustdoc, ≥80% line coverage overall and ≥95%
domain branch coverage. CI gates must all pass before merge.

## Consequences

Slightly slower feature delivery in exchange for regression safety. Coverage
is measured with `cargo llvm-cov`; a regression fails CI.

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · delivery:
[TASKS.md](../../TASKS.md) G1.
