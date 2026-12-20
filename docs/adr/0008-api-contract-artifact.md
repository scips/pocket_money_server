# ADR-0008: API contract artifact

- Status: locked
- Date: 2026-12-20

## Context

The client's ADR-0008 is open because no generated contract artifact existed.
The REST client is currently hand-typed, which invites drift between the two
repos.

## Decision

Publish a checked-in `docs/openapi.json`, served at `GET /v1/openapi.json`,
as the stable contract. The client can generate request/response types from it;
interface changes MUST update the artifact in the same PR. This closes the
server side of client ADR-0008.

## Consequences

No generator toolchain or build-time network access is needed. Drift is caught
by review (and a CI check may compare a generated doc later). A generator with a
drift gate can be added by a new ADR without changing the contract.

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · related: client
ADR-0008 · delivery: [TASKS.md](../../TASKS.md) G4.
