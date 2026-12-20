# AGENTS.md

Binding instructions for AI coding agents working in this repository
(humans welcome too). Precedence: **cited standards > this file > convenience**.
[README](README.md) carries operator context; this file carries the rules;
[ARCHITECTURE.md](ARCHITECTURE.md) carries diagrams; [TASKS.md](TASKS.md) is the
single source of truth for status. Do not duplicate status here.

## 1. Project

`pocket_money_server` is the authoritative REST backend for a family allowance
and chore app. It owns all domain data and enforces the rules;
`pocket_money_client` is its only consumer. There is no UI in this repo.

The client's first EPIC is local-only ([client
ADR-0011](../pocket_money_client/docs/adr/0011-local-allowance-epic.md)); this
server is the target of the later integration EPICs (client TASKS G3–G6). It
publishes a checked-in OpenAPI document so the client can generate types and
close its ADR-0008.

This file states direction and rules only: module layout (§3), one-way
dependencies (§6), binding standards (§8), decisions (§16). Release history and
current version live in `CHANGELOG.md`; delivery status lives in `TASKS.md`.

## 2. Non-negotiables

1. **Test-driven development.** For every new behavior and bug fix: failing
   test first, then minimal code to pass, then refactor; both in the same PR.
2. **Standards first.** §8 are normative; deviation needs an ADR + this file.
3. **Security is a feature.** Passwords hashed with Argon2id; JWTs signed with
   HS256; secrets only from env; no secrets, credentials, PII, or raw
   SQL/driver messages in logs, responses, or telemetry. HTTPS only at the edge.
4. **Documentation lives with the code.** Rustdoc on every public item; every
   ADR records the *why*, not the *what*.
5. **Rust constraints.** No `unsafe`; no `unwrap`/`expect`/`panic!` in library
   code outside tests; fallible paths return `Result`. `expect` is allowed only
   in one-time startup init with an invariant message.
6. **Small files.** One primary type/concern per file; aim ≤ 300 lines; split
   grab-bags.
7. **Session hygiene.** Start: `./scripts/check-base.sh` as baseline; end:
   re-run and diff to report exactly which files changed.

## 3. Repository map

```
pocket_money_server/
├── Cargo.toml  Cargo.lock           manifest + pinned dependency graph
├── rust-toolchain.toml              pinned Rust toolchain
├── .cargo/config.toml               cargo aliases (check, ci-local, …)
├── .env.example  .gitignore         env template; secrets never committed
├── AGENTS.md  README.md  ARCHITECTURE.md  TASKS.md  CHANGELOG.md
├── Dockerfile  docker-compose.yml   local Postgres + service image
├── src/
│   ├── main.rs                      entrypoint: config, pool, migrations, router
│   └── bin/seed.rs                  dev-only family/parent bootstrap binary
│   ├── lib.rs                       crate root; module declarations
│   ├── config/                      env + constants (leaf; imports nothing above)
│   ├── shared/                      AppError/Result, Clock, Money, RFC 3339 time
│   ├── domain/                      pure entities + repository traits
│   │   ├── entities/                Child, Allowance, Payout, Chore, LedgerEntry
│   │   └── repositories/            async traits only — no I/O, no sqlx
│   ├── application/                 use-cases / services (orchestration)
│   ├── infrastructure/              adapters: postgres, jwt, password, clock, memory
│   └── interface/                   axum router, DTOs, extractors, error mapping
├── migrations/                      sqlx migrations — the one source of schema truth
├── docs/adr/                        ADR-0001-….md, one decision per file
├── docs/openapi.json                checked-in API contract artifact
├── scripts/                         check-base, ci-local helpers
├── tests/                           cross-cutting tests; co-located #[cfg(test)]
└── .github/workflows/ci.yml         CI gates
```

**Dependency rule (strictly one-way):**
`interface → application → domain ← infrastructure`, with `config` and
`shared` as leaves. `domain` imports only `shared`/`config` types and MUST NOT
import `sqlx`, `axum`, `tokio::net`, `infrastructure`, or `application`.
`infrastructure` implements traits declared in `domain` and is injected at the
composition root (`main.rs`). `interface` never imports `infrastructure`
directly; it goes through `application`. No cycles. This is a review-enforced
convention in one crate; flag violations in review, split into crates via ADR
if discipline breaks down.

## 4. Toolchain

- Rust **1.100.1** (edition 2021), pinned in `rust-toolchain.toml`; Cargo.
- Stack: Axum **0.8** + Tokio **1**, PostgreSQL **16** via sqlx **0.8**,
  jsonwebtoken **9**, Argon2id **0.5**. Versions pinned in `Cargo.toml` /
  `Cargo.lock`.
- Idioms expected: `Result<T, E>` instead of thrown control-flow across layers,
  pure functions in `domain`, exhaustive `match` with a `never` arm, dependency
  injection via `Arc<dyn Trait>` at the composition root.
- Style: `rustfmt` defaults; `clippy -D warnings` with pedantic lint set in
  `lib.rs`.

## 5. Commands

| Task | Command |
|---|---|
| Build | `cargo build --release` |
| Run | `cargo run` (or `docker compose up --build`) |
| All tests | `cargo test --all-targets` |
| One test / module | `cargo test --lib domain::entities::allowance::tests` |
| Lint | `cargo clippy --all-targets -- -D warnings` |
| Format | `cargo fmt` (`cargo fmt -- --check` in CI) |
| Docs | `cargo doc --no-deps` (warning-free) |
| Coverage | `cargo llvm-cov --all-targets` (≥ 80% lines) |
| Regenerate contract | N/A — `docs/openapi.json` is checked in and reviewed (ADR-0008) |
| Integrity snapshot | `./scripts/check-base.sh` |
| Local CI mirror | `./scripts/ci-local.sh` |

CI gates — ALL must pass before merge: `cargo fmt --check`,
`cargo clippy -- -D warnings`, `cargo test --all-targets`,
`cargo llvm-cov` (≥80%, no regressions), `cargo build --release`,
`cargo doc --no-deps`. Provider: GitHub Actions.

## 6. Architecture rules

- **Layout (settled)** ([ADR-0001](docs/adr/0001-layered-layout.md)): clean
  layered `interface → application → domain ← infrastructure`; `config`/`shared`
  are leaves.
- **`domain` is pure.** No I/O, no framework types, no `sqlx`; entities and
  repository traits only. Business rules (accrual, payout limit, chore status
  graph, money invariants) live here and are unit-tested without a database.
- **Storage is a trait** ([ADR-0004](docs/adr/0004-postgres-authoritative.md)):

  ```rust
  #[async_trait]
  pub trait ChoreRepository: Send + Sync {
      async fn list(&self) -> Result<Vec<Chore>>;
      async fn get(&self, id: Uuid) -> Result<Chore>;
      async fn insert(&self, chore: &Chore) -> Result<Chore>;
      async fn update(&self, chore: &Chore, expected_version: u32)
          -> Result<Chore>;
  }
  ```

  Backends are selected at composition time in `main.rs` — no backend logic in
  the trait or the application layer.
- **`config` is a leaf.** Env/constants only; imports nothing from `src/`.
- **Errors:** `AppError` enum (`validation`, `notFound`, `auth`, `conflict`,
  `internal`); map every kind to a safe client error — raw driver messages
  MUST NOT reach clients. Details go to redacted server logs only.
- **Time:** UTC everywhere; serialize as RFC 3339 with `Z`; clock behind one
  injectable seam (`shared::clock::Clock`) so tests can fake "now".
- **Money:** integer minor units (`i64`) + ISO 4217 alpha-3 code; never floating
  point for amounts; no formatting in the domain.

## 7. Data model (binding)

| Entity | Key fields | Notes |
|---|---|---|
| `Child` | `id`, `display_name`, `family_id`, `avatar_url?`, `created_at`, `updated_at`, `version` | Mirror of client `ChildProfile` |
| `Allowance` | `id`, `child_id`, `amount_minor`, `currency`, `cadence` (`weekly`/`monthly`), `start_date`, `active`, `version` | Exactly one active per child |
| `Payout` | `id`, `child_id`, `amount_minor`, `currency`, `paid_at`, `note?` | Parent-recorded cash out; append-only; reduces available balance |
| `Chore` | `id`, `family_id`, `assignee_id`, `title`, `description?`, `reward_minor`, `currency`, `status`, `due_date?`, `version`, timestamps | Status graph below |
| `LedgerEntry` | `id`, `child_id`, `type` (`allowance`/`chore`/`adjustment`), `amount_minor`, `currency`, `reference_id`, `created_at` | Append-only; balance derived |

Normative invariants:

- Amounts are non-negative integers in minor units with a valid ISO 4217 code;
  payouts MUST be strictly positive.
- Exactly one **active** allowance per child (enforced by a unique partial
  index).
- Accrual is in whole periods from `start_date`, no proration: weekly =
  `floor(days_since(start_date) / 7)`; monthly = whole calendar anniversaries,
  day clamped to the last day of short months; zero before `start_date`.
- `available_balance(as_of) = accrued(as_of) − Σ payouts paid by as_of`. A
  payout MUST NOT exceed available balance at `paid_at`; payouts are
  append-only; overdraws return a `validation` error.
- Chore status transitions ONLY `open → claimed → approved → paid`; no skips or
  backward transitions; `approved` requires a parent reviewer.
- `version` increments on every stored mutation; `ETag` derives deterministically
  from `version` as `"v{version}"`; `If-Match` accepts that ETag or a bare
  version.
- All cache data is disposable; the server is authoritative.

Lifecycle graph (chores):

```mermaid
stateDiagram-v2
    [*] --> open
    open --> claimed: child claims
    claimed --> approved: parent approves
    approved --> paid: server pays out
    paid --> [*]
```

## 8. Standards (normative)

| Standard | Reference | Rule in this repo |
|---|---|---|
| BCP 14 keywords | [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119), [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174) | MUST / MUST NOT / SHOULD / MAY as stated in §2 |
| Semantic Versioning | [SemVer 2.0.0](https://semver.org/) | Service releases and CHANGELOG sections (§14) |
| Currency codes | [ISO 4217](https://www.iso.org/iso-4217-currency-codes.html) | All money fields use a valid alpha-3 code |
| Timestamps | [RFC 3339](https://www.rfc-editor.org/rfc/rfc3339) | UTC with `Z`, never local time on the wire |
| JWT | [RFC 7519](https://www.rfc-editor.org/rfc/rfc7519) | Access/refresh token format; claims validated before use |
| HTTP semantics | [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110) | REST verbs/statuses; this server defines the concrete contract |

The binding/reference status of each row is defined by
[ADR-0005](docs/adr/0005-standards-profile.md): all rows are **binding** except
RFC 9110, which is **reference** (the server defines the contract).

## 9. Interface / API contract (rules)

JSON over HTTPS, URL-prefixed `/v1`. Full machine-readable contract:
[docs/openapi.json](docs/openapi.json).

| Flow | Method / path | Scope | Notes |
|---|---|---|---|
| Sign in | `POST /v1/auth/login` | public | Access + refresh tokens |
| Refresh | `POST /v1/auth/refresh` | public | Rotates access token; single-flight on client |
| Logout | `POST /v1/auth/logout` | authenticated | Client discards both tokens |
| List children | `GET /v1/children` | parent | Family-scoped |
| Create child | `POST /v1/children` | parent | Validated input |
| List allowances | `GET /v1/children/:id/allowances` | parent | One active per child |
| Define/update allowance | `POST /v1/children/:id/allowances`, `PATCH /v1/allowances/:id` | parent | `If-Match` on PATCH |
| Balance | `GET /v1/children/:id/balance` | parent | `accrued`, `paid_out`, `available` as of `?as_of` |
| List payouts | `GET /v1/children/:id/payouts` | parent | Append-only |
| Record payout | `POST /v1/children/:id/payouts` | parent | Rejects overdraw |
| List chores | `GET /v1/chores` | parent/child | Filtered by family/child |
| Claim/approve/pay chore | `PATCH /v1/chores/:id` | child/parent/system | `If-Match` + status graph |
| List ledger | `GET /v1/children/:id/ledger` | parent | Derived balance entries |
| OpenAPI document | `GET /v1/openapi.json` | public | Checked-in artifact |
| Health | `GET /health`, `GET /health/ready` | public | Liveness / readiness |

- **Auth:** Bearer JWT in `Authorization`; access token short-lived, refresh
  token long-lived; refresh on 401. ([ADR-0003](docs/adr/0003-rest-https-jwt-interface.md))
- **Concurrency:** `If-Match` required on mutations → 400 if absent, 412 on
  version mismatch; client maps 412 to `conflict` and resyncs.
- **Validation:** deny unknown fields (`serde(deny_unknown_fields)`); validate
  domain invariants before mutation; bad input → 422/400 `validation`, never
  silently dropped.
- All error bodies uniform and safe: `{"error":{"kind":…,"message":…}}`;
  5xx details generic, specifics to redacted logs.
- Versioning: base URL carries `/v1`; `supportedApiMajor` pinned in `config`;
  a mismatch is rejected (ADR-0008 publishes the contract artifact).

## 10. Storage rules

- Default backend: **PostgreSQL 16**; schema owned by sqlx migrations in
  `migrations/`; pool built once in `main.rs` and injected as traits.
- **Atomic writes** ([ADR-0004](docs/adr/0004-postgres-authoritative.md)): each
  mutation is one SQL transaction with a version check (`WHERE version = ?`);
  a failed transaction leaves no partial row; ledger/payout writes are append
  only.
- Schema lives once in `migrations/` and feeds all repositories — MUST stay in
  lockstep; schema changes require a new migration + ADR.
- Backups = `pg_dump` on a schedule, restores tested in CI; runbook in README.

## 11. Security rules

Checklist for every new / changed surface:

- [ ] Authenticated (Bearer JWT; scopes `parent`, `child`)
- [ ] Input validated (deny unknown fields + domain validation)
- [ ] Rate-limited at the reverse proxy; per-endpoint backoff documented
- [ ] Audited (actor id, action, entity id, UTC timestamp; **no** secrets/PII)
- [ ] Error mapping picks a safe detail per error kind (no paths/SQL/stacks)
- [ ] Transport applies (HTTPS only at edge; TLS 1.2+; pinning deferred —
      [ADR-0010](docs/adr/0010-tls-at-edge.md))

Key/secret handling: no secrets in source or git; JWT signing key and DB URL
come only from env (`.env` gitignored, CI secrets). Passwords are Argon2id
hashes; refresh tokens are opaque random tokens stored hashed at rest.

## 12. Testing policy (TDD)

**Red → green → refactor, in one PR.**

| Layer | Location | What |
|---|---|---|
| Domain | `src/domain/**/*.rs` `#[cfg(test)]` | Entities, accrual, payout limit, status graph, money — pure, no DB |
| Application | `src/application/**/*.rs` `#[cfg(test)]` | Services with in-memory fake repositories |
| Infrastructure | `src/infrastructure/**/*.rs` `#[cfg(test)]` | JWT/password round-trips; SQL via `#[ignore]` integration tests |
| Interface | `tests/api.rs` | Router against in-memory repos: auth, `If-Match`, error mapping |
| Contract | `tests/api.rs` | Same HTTP contract exercised per backend |

- Determinism: inject `Clock`; no real network or database in unit tests;
  `Utc::now` is behind the clock seam.
- Coverage targets (locked, §16): **≥80% lines overall**, no regression;
  **domain ≥95% branches**. Measured under the scope in
  [ADR-0011](docs/adr/0011-coverage-scope.md): unit tests cover all layers;
  PostgreSQL adapters, env config, and startup wiring are verified by the
  DB-gated integration tests in `tests/postgres.rs` (CI supplies PostgreSQL)
  and are excluded from the unit-coverage denominator.

## 13. Code style

- Rustdoc on every public domain/application item; documented examples compile
  (`cargo test --doc`).
- `Result<T, AppError>` across boundaries; no `Box<dyn Error>` in public APIs;
  no `unwrap`/`expect` in library code.
- Exhaustive `match` with a `never` arm; no `unsafe`; no `panic!` in request
  paths.
- Directory modules use `mod.rs` façades + sibling submodules; one primary type
  per file.
- **Edits:** apply file changes through the editor tool, never shell heredocs or
  `echo`/`printf` — that is the fragile path.
- **Dependencies:** every addition needs a one-paragraph PR justification
  (what it replaces, maintenance status, size). Baseline set: Axum, Tokio,
  sqlx, serde, jsonwebtoken, argon2, uuid, chrono, thiserror, tracing.

## 14. Changelog / versioning

`CHANGELOG.md` records **Keep a Changelog** format with dated
`## [X.Y.Z] - YYYY-MM-DD` sections; versions follow
[SemVer](https://semver.org/) and MUST match `Cargo.toml` `version`.

Rules:

- Every user-visible change is released in the **same PR**; bump `Cargo.toml`,
  refresh `Cargo.lock`, create an annotated tag `vX.Y.Z`.
- Service releases use SemVer; API compatibility is tracked separately in
  `config` (`supported_api_major`).
- Never rewrite dated sections; corrections get a new dated section.
- Pure refactors / test-only / doc-internal changes need no entry — say so in
  the PR description.

## 15. Definition of Done (every PR)

- [ ] New / changed behavior covered by tests **written first**
- [ ] `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`,
      `cargo llvm-cov`, `cargo build --release`, `cargo doc --no-deps` green
- [ ] Coverage targets not regressed (§12)
- [ ] Public API documented; docs warning-free
- [ ] Interface changed ⇒ `docs/openapi.json` updated (no drift, ADR-0008)
- [ ] §11 security checklist applied to new / changed surfaces
- [ ] Contract / standard changed ⇒ AGENTS.md + README + ADR in same PR
- [ ] `CHANGELOG.md` entry added per §14 — or PR says why not
- [ ] `Cargo.lock` committed; dependency additions justified (§13)

## 16. Decision register

Process: discuss → **ADR** in `docs/adr/` (numbered, short) → update this file
(and README where user-visible) → implement test-first. Status: locked, open,
deferred, out of scope. Delivery order lives in `TASKS.md`, not here.

| # | Decision | Default / outcome | Status |
|---|---|---|---|
| ADR-0001 | Layer layout | Clean layered, one-way, domain pure | locked |
| ADR-0002 | Stack | Rust 1.100 / Axum 0.8 / Tokio / PostgreSQL 16 | locked |
| ADR-0003 | Interface / auth | REST/HTTPS `/v1` + JWT access/refresh | locked |
| ADR-0004 | Storage | PostgreSQL 16 authoritative; sqlx migrations; atomic writes | locked |
| ADR-0005 | Standards profile | BCP14, SemVer, ISO4217, RFC3339, JWT binding; RFC9110 reference | locked |
| ADR-0006 | Quality policy | TDD, clippy -D warnings, rustdoc, ≥80% coverage | locked |
| ADR-0007 | Config / deploy | Env config, Docker image, migrations on startup | locked |
| ADR-0008 | API contract artifact | Checked-in `docs/openapi.json`; closes client ADR-0008 | locked |
| ADR-0009 | Concurrency / ETag | `If-Match` → 400 absent / 412 mismatch; `ETag = "v{n}"` | locked |
| ADR-0010 | TLS at edge | HTTPS/TLS 1.2+ at reverse proxy; pinning deferred | deferred |
| ADR-0011 | Coverage scope | Unit coverage excludes DB adapters/config/startup; DB tests in CI | locked |
