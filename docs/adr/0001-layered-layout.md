# ADR-0001: Layered one-way layout

- Status: locked
- Date: 2026-12-20

## Context

The client uses a clean layered layout with a pure domain. Mirroring it on the
server keeps the two repos cognitively identical and makes the domain rules
portable (they are currently implemented on-device in the client EPIC-1).

## Decision

`interface → application → domain ← infrastructure`, with `config` and `shared`
as leaves. `domain` is pure: no sqlx, axum, or I/O. Backends are injected as
`Arc<dyn Trait>` at the composition root in `main.rs`.

## Consequences

One crate, so dependency direction is a review convention, not compiler-enforced
(ADR-0002). Violations are flagged in review; if discipline breaks, split into
crates via a new ADR.

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · delivery:
[TASKS.md](../../TASKS.md) G1.
