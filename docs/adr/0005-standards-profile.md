# ADR-0005: Standards profile

- Status: locked
- Date: 2026-12-20

## Context

AGENTS.md §8 lists standards; their binding status must be explicit so agents do
not guess which are mandatory. This mirrors the client's profile.

## Decision

Binding: BCP 14 keywords (RFC 2119 / RFC 8174), SemVer 2.0.0, ISO 4217, RFC
3339, and RFC 7519 (JWT). Reference only: RFC 9110 for HTTP semantics — this
server defines the concrete contract. MIT is the project license.

## Consequences

Conformance is checkable in review and CI. Deviating from a binding row requires
changing this ADR and AGENTS.md in the same PR.

Back to [AGENTS.md §16](../../AGENTS.md#16-decision-register) · delivery:
[TASKS.md](../../TASKS.md) G1.
