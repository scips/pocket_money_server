# Architecture

Descriptive companion to [AGENTS.md](AGENTS.md). Division of labour:
**AGENTS.md is prescriptive** (binding rules), **this file is descriptive**
(how the pieces fit together), **README.md is for operators** (install & use),
**TASKS.md holds status**. Where this file and AGENTS.md disagree, AGENTS.md
wins; changing a diagram here requires the AGENTS.md / ADR update that
justifies it. Diagrams are intentionally **light** — a mental model, not a spec.

## System overview

`pocket_money_server` is one node in a two-repo system. It owns the authoritative
domain data and enforces the rules. `pocket_money_client` currently runs a
local-only first EPIC
([client ADR-0011](../pocket_money_client/docs/adr/0011-local-allowance-epic.md));
this service is the target of its later integration EPICs. The client publishes
no server process; this repo owns ports, schema, and backups.

```mermaid
flowchart LR
    Family["Parents &amp; children"] --> App["pocket_money_client<br/>React Native UI"]
    App -->|"REST/HTTPS + JWT (later EPIC)"| Srv["pocket_money_server<br/>source of truth"]
    App --> Local[("on-device SQLite<br/>EPIC-1 authoritative")]
    Srv --> DB[("PostgreSQL 16<br/>authoritative")]
    Env["Env / CI secrets"] --> Srv
```

## Module / layer dependencies

Strictly one-way, per [AGENTS.md §6](AGENTS.md#6-architecture-rules):

```mermaid
flowchart TD
    I["interface (axum)"] --> A["application"]
    A --> D["domain"]
    INF["infrastructure"] -->|"implements traits"| D
    C["config"] --> A
    S["shared"] --> D
    M["main.rs"] -->|"injects adapters"| I
```

`domain` has no I/O and no framework types; `infrastructure` is the only module
that touches PostgreSQL, JWT, or password hashing. File layout (`mod.rs` façade
+ sibling submodules): see the repository map in
[AGENTS.md §3](AGENTS.md#3-repository-map).

## A payout's life

```mermaid
sequenceDiagram
    actor Parent
    participant UI as Client (later EPIC)
    participant H as Payout handler
    participant S as PayoutService
    participant A as Allowance/Payout repos
    participant DB as PostgreSQL
    Parent->>UI: record payout (amount, note)
    UI->>H: POST /v1/children/:id/payouts (Bearer)
    H->>S: record(child, amount, currency, paid_at)
    S->>A: active allowance + balance(as_of=paid_at)
    S->>S: validate positive + ≤ available
    S->>A: insert payout (one transaction)
    A->>DB: BEGIN; INSERT; COMMIT
    DB-->>S: payout row
    S-->>H: Payout
    H-->>UI: 201 + payout
```

## Storage

PostgreSQL is authoritative. The schema lives once in `migrations/` and is
applied at startup via `sqlx::migrate!`. Every mutation checks `version` inside
one transaction, so a stale write yields 412 instead of a lost update. The
client's local store is a disposable projection once it goes online.

```mermaid
flowchart LR
    Svc["Application services"] -->|"traits"| Repo["infrastructure::postgres"]
    Repo --> Tx["transaction + version check"]
    Tx --> DB[("PostgreSQL 16")]
    Mem["infrastructure::memory (tests)"] -->|"same traits"| Svc
    Mig["migrations/"] --> DB
```

The same HTTP contract in `tests/api.rs` runs against the in-memory backends;
SQL integration tests are `#[ignore]`d unless a database is available. This is
what keeps the backend switch safe (AGENTS.md §12).

## Deployment shape

- Single Rust binary (Docker image) behind a TLS-terminating reverse proxy.
- Config from env; migrations run on startup; health endpoints for probes.
- Backups: scheduled `pg_dump`, restore drill in CI; runbook in README.
- External inputs: `pocket_money_client` REST traffic, env/CI secrets, and the
  database. Observability: structured logs with redaction; no PII/tokens.
