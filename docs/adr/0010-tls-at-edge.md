# ADR-0010: TLS at the edge

- Status: deferred
- Date: 2026-12-20

## Context

Client and server exchange JWTs and family financial data. Plaintext HTTP is
never acceptable; the app already requires HTTPS.

## Decision

Terminate TLS 1.2+ at a reverse proxy in every non-local environment; the Rust
service listens on plain HTTP internally. Certificate pinning is deferred until
a production release.

## Consequences

Simple service deployment and cert rotation at the proxy. Pinning, when added,
must be coordinated with the client (its ADR-0010) and recorded in both repos.

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · delivery:
[TASKS.md](../../TASKS.md) G5.
