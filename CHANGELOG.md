# Changelog

All notable changes to this project are documented in this file. The format is
based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions
follow [SemVer](https://semver.org/). Section headers are dated and never
rewritten; corrections get a new dated section.

## [Unreleased]

### Added

- Documentation skeleton generated from `BOOTSTRAP.md`: `AGENTS.md`,
  `ARCHITECTURE.md`, `TASKS.md`, `README.md`, ADR-0001…ADR-0011, and the
  checked-in OpenAPI contract artifact (2026-12-20, docs-only; no behavior
  changed).
- Cargo workspace scaffold, pinned toolchain, local PostgreSQL Compose setup,
  CI workflow, and session/quality scripts (2026-12-20; tooling only).
- Pure domain: `Child`, `Allowance` (whole-period weekly/monthly accrual with
  short-month clamping), `Payout` (positive, non-overdrawing, append-only),
  `Chore` status graph with actor scopes, `LedgerEntry`, integer minor-unit
  money with ISO 4217 validation (2026-12-20).
- Async repository traits and adapters: in-memory (tests) and PostgreSQL 16
  (authoritative) with transactional, version-checked writes and 412 conflicts;
  schema owned by `migrations/0001_init.sql` (2026-12-20).
- Application services: Argon2id login, HS256 access/refresh JWTs with hashed
  refresh tokens, children, allowances, derived balance, payouts, chores, and
  ledger (2026-12-20).
- HTTP surface at `/v1`: authenticated JSON endpoints, `If-Match`/ETag
  concurrency, deny-unknown-fields input, uniform safe error envelopes, health
  probes, and `GET /v1/openapi.json` (2026-12-20).
- Test suite: 43 unit tests plus 5 end-to-end HTTP contract tests against
  in-memory backends, and DB-gated integration tests for the PostgreSQL
  adapters (2026-12-20).
- Dev bootstrap binary `src/bin/seed.rs` for local family/parent creation
  (2026-12-20).
