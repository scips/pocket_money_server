# ADR-0009: ETag and optimistic concurrency

- Status: locked
- Date: 2026-12-20

## Context

The client sends `If-Match: <version>` on mutations and maps 412 to its
`conflict` error kind with a resync. The server needs a deterministic ETag and a
conflict rule that prevents lost updates.

## Decision

Every versioned row returns `ETag: "v{version}"`. Mutations MUST send `If-Match`
(400 when absent); the server accepts the quoted ETag or a bare version and
compares it with the stored version. Mismatch → 412 with a `conflict` error body.
Writes use `WHERE version = ?` inside one transaction.

## Consequences

Concurrent edits fail safely rather than silently overwriting; the client
resyncs on 412. Non-versioned appends (payouts, ledger) are unaffected.

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · delivery:
[TASKS.md](../../TASKS.md) G4.
