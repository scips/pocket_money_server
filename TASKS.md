# Tasks

Implementation checklist for `pocket_money_server`. **This file is the single
source of truth for implementation status**: AGENTS.md states the direction and
rules; README.md describes install/use; ARCHITECTURE.md holds diagrams. Every
step below carries a `[ ]` / `[x]` marker; do not restate progress in the other
documents.

**Working protocol**

- **Checkpoints (⏸):** after each group the agent **asks the maintainer to
  continue** before starting the next group (keeps work reviewable).
- TDD per [AGENTS.md §12](AGENTS.md#12-testing-policy-tdd): failing test first,
  then minimal code, same PR.
- Every group ends with: gates green (`fmt`, `clippy`, `test`, `llvm-cov`,
  `build`, `doc`), `CHANGELOG.md` entry per
  [AGENTS.md §14](AGENTS.md#14-changelog--versioning), and this file updated.
- Open decisions (AGENTS.md §16) are consulted at the group that needs them, at
  the preceding ⏸ checkpoint.

## Finish plan (v0.1.0)

Decisions locked 2026-12-20 (docs-only, done): Rust/Axum/PostgreSQL stack, clean
layered one-way layout, REST/HTTPS with JWT, PostgreSQL authoritative with
migrations, checked-in OpenAPI artifact, TDD with strict quality gates, and
safe-default constraints. The contract mirrors `pocket_money_client`'s canonical
domain model (allowance accrual, payouts, chore status graph).

- [x] Step 0 (docs-only): ADRs + updates to AGENTS.md, README.md, TASKS.md,
      CHANGELOG.md. No behavior changed.

## G1 — Scaffold & toolchain

⏸ checkpoint after this group (asks: "Does the Cargo layout, pinned crate set,
and layer structure match expectations before we build on it?")

- [x] Pin Rust 1.100.1 (`rust-toolchain.toml`) and core crates (`Cargo.toml`,
      `Cargo.lock`); add aliases, `.env.example`, `.gitignore`
- [x] Add Docker/Compose for PostgreSQL 16 and a CI workflow mirroring
      `./scripts/ci-local.sh`
- [x] Create layer modules (`config`, `shared`, `domain`, `application`,
      `infrastructure`, `interface`) with `mod.rs` façades
- [x] gates green; CHANGELOG entry

## G2 — Domain rules & pure tests (TDD)

Needs decision(s): none (ADR-0005/0006 locked).

⏸ checkpoint after this group (asks: "Do accrual, payout limit, money and chore
transitions match the client's model before we persist them?")

- [x] Red → green: `Clock`, `Money`/ISO-4217, `AppError`/`Result` in `shared`
- [x] Red → green: accrual (weekly `floor(days/7)`, monthly clamped
      anniversaries, no proration) in `domain/entities/allowance.rs`
- [x] Red → green: `Payout` positive + ≤ available balance at `paid_at`,
      append-only, in `domain/entities/payout.rs`
- [x] Red → green: chore status graph `open → claimed → approved → paid` and
      parent-reviewer rule in `domain/entities/chore.rs`
- [x] Repository traits in `domain/repositories` (no sqlx/axum imports)
- [x] domain branch coverage ≥95%; gates green; CHANGELOG entry

## G3 — Persistence & repositories

Needs decision(s): ADR-0004 (locked) — PostgreSQL authoritative; ADR-0011
(coverage scope).

- [x] `migrations/0001_init.sql`: tables, unique partial index for one active
      allowance, append-only payout trigger, version columns
- [x] `infrastructure/postgres`: pool + repository impls with transactional,
      version-checked writes and 412 on mismatch
- [x] `infrastructure/memory`: in-memory repos for tests (same traits)
- [x] DB integration tests (`#[ignore]`) for transactions + conflict; wired
      into CI with a PostgreSQL service
- [x] gates green; CHANGELOG entry
- ⏸ checkpoint (asks: "Is the schema the contract we want the client to
      reconcile against?")

## G4 — Auth & HTTP surface

Needs decision(s): ADR-0008 (locked) — checked-in `docs/openapi.json`.

- [x] `infrastructure/auth`: Argon2id password hashing, HS256 JWT
      access/refresh tokens, refresh-token hashing at rest
- [x] `application` services: auth, children, allowance/balance, payout, chore,
      ledger
- [x] `interface`: axum router, DTOs with `deny_unknown_fields`, auth extractor,
      `If-Match` parsing, safe error mapping, health + OpenAPI endpoints
- [x] `tests/api.rs`: HTTP contract (auth, 400/412/422, safe error bodies)
      against in-memory backends
- [x] gates green; CHANGELOG entry
- ⏸ checkpoint (asks: "Are the auth flow and error mapping the contract the
      client should build against?")

## G5 — Integration & hardening

Needs decision(s): ADR-0010 (deferred) — TLS at edge.

- [x] Wire composition root (`main.rs`): config → pool → migrations → traits →
      router; graceful shutdown; dev seed binary
- [x] Apply the [AGENTS.md §11](AGENTS.md#11-security-rules) checklist to every
      surface; safe error envelopes; no secrets/PII in logs
- [x] Backup/restore runbook (`pg_dump`), coverage-scope policy, performance
      pass; docs/ADRs reconciled
- [ ] TLS termination config at the edge (ADR-0010 deferred to production)
- [ ] Release v0.1.0: annotated tag + CHANGELOG dated section (pending git
      repository initialization)
- [ ] gates green; CHANGELOG entry for the release

## Decisions (mirrors AGENTS.md §16)

| # | Decision | Default | Needed by / status |
|---|---|---|---|
| ADR-0001 | Layer layout | Clean layered, one-way, domain pure | locked — G1 |
| ADR-0002 | Stack | Rust 1.100 / Axum / Tokio / PostgreSQL 16 | locked — G1 |
| ADR-0003 | Interface / auth | REST/HTTPS `/v1` + JWT access/refresh | locked — G4 |
| ADR-0004 | Storage | PostgreSQL authoritative; migrations; atomic writes | locked — G3 |
| ADR-0005 | Standards profile | BCP14, SemVer, ISO4217, RFC3339, JWT binding | locked — G1 |
| ADR-0006 | Quality policy | TDD, clippy -D warnings, ≥80% coverage | locked — G1 |
| ADR-0007 | Config / deploy | Env config, Docker image, startup migrations | locked — G1/G5 |
| ADR-0008 | API contract artifact | Checked-in `docs/openapi.json` | locked — G4 |
| ADR-0009 | Concurrency / ETag | `If-Match` → 400/412; `ETag="v{n}"` | locked — G4 |
| ADR-0010 | TLS at edge | HTTPS/TLS 1.2+ at proxy; pinning deferred | deferred — G5 |
| ADR-0011 | Coverage scope | Unit coverage excludes DB/config/startup; DB tests in CI | locked — G3/G5 |
