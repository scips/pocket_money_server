# ADR-0007: Config and deployment

- Status: locked
- Date: 2026-12-20

## Context

Dev, staging, and production differ in database and signing secrets; secrets
must not enter source control, and schema changes must be repeatable.

## Decision

All runtime settings come from env (`DATABASE_URL`, `JWT_SECRET`, `BIND_ADDR`,
TTLs, `SUPPORTED_API_MAJOR`, logging). Ship one Docker image; run sqlx migrations
on startup; expose `/health` and `/health/ready` for probes. `.env` is
gitignored; CI secrets supply values.

## Consequences

One artifact promotes across environments; a bad env value fails fast at
startup. Adding a setting requires updating `.env.example`, README, and this
ADR.

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · delivery:
[TASKS.md](../../TASKS.md) G1/G5.
