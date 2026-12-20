# ADR-0004: PostgreSQL authoritative store

- Status: locked
- Date: 2026-12-20

## Context

The server is the source of truth; the client's SQLite/local store is disposable
once sync lands. Data must survive restarts and concurrent writes must not be
lost.

## Decision

PostgreSQL 16 with the schema owned exclusively by sqlx migrations in
`migrations/`. Every mutation runs in one transaction with a `WHERE version = ?`
check; a mismatch returns 412. Ledger and payout rows are append-only. A unique
partial index enforces one active allowance per child. Backups use `pg_dump`.

## Consequences

Strong consistency and simple backup/restore; requires a running database in
development (provided by Docker Compose) and makes schema changes a deliberate,
migration-driven act.

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · delivery:
[TASKS.md](../../TASKS.md) G3.
