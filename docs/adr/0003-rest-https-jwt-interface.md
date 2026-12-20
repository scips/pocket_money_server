# ADR-0003: REST/HTTPS API with JWT

- Status: locked
- Date: 2026-12-20

## Context

`pocket_money_client` is the only consumer and already specifies `GET`/`POST`/
`PATCH` JSON at `/v1` with a Bearer JWT, access in memory and refresh in the OS
secure store. This repo owns the server side of that contract.

## Decision

Expose JSON endpoints under `/v1`; authenticate with HS256 Bearer JWTs (short
access, long refresh). Refresh tokens are random and stored hashed. Publish the
contract as a checked-in OpenAPI document (ADR-0008). No public library or CLI.

## Consequences

Auth and error mapping live in `infrastructure/auth` and `interface/http`. The
client can refresh on 401 with a single-flight lock; TLS is terminated at the
edge (ADR-0010).

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · delivery:
[TASKS.md](../../TASKS.md) G4.
