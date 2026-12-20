# pocket_money_server

**pocket_money_server** is the authoritative REST backend for a family
allowance and chore app. It owns all domain data, enforces the rules, and is the
target of `pocket_money_client`'s later integration EPICs (its first EPIC runs
entirely on-device; see
[client ADR-0011](../pocket_money_client/docs/adr/0011-local-allowance-epic.md)).
No UI lives here.

## Why

The client's local EPIC needs a self-contained allowance tracker; sync and
multi-device state come later. Building the server now, with the same domain
rules and a published contract, means the client can generate types and switch
from local to server-backed storage without changing the allowance math.

## Features

- Whole-period allowance accrual (weekly / monthly with short-month clamping)
- Available balance = accrued − payouts; payouts are append-only and bounded
- Chore lifecycle `open → claimed → approved → paid` with parent approval
- REST/HTTPS `/v1` with JWT access + refresh tokens and `If-Match` concurrency
- Checked-in OpenAPI document (`GET /v1/openapi.json`) for client type generation
- PostgreSQL 16 as authoritative store; disposable client cache reconciles later

## Quickstart (five minutes)

Prerequisites: Rust 1.100.1 (via `rust-toolchain.toml`), Docker with Compose,
and `curl`. **No client is required to run the API.**

```bash
git clone <your-fork-url> pocket_money_server && cd pocket_money_server
cp .env.example .env                 # adjust if needed
docker compose up -d db              # PostgreSQL 16 on :5432
cargo run                            # migrations run on startup, API on :3000
curl http://localhost:3000/health
```

The API is JSON over HTTP on `localhost:3000`. Terminate TLS at a reverse proxy
in any non-local environment. Bootstrap a dev login with the seed binary:

```bash
cargo run --bin seed            # creates parent@example.test / password123
curl -sS http://localhost:3000/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"parent@example.test","password":"password123"}'
```

The seed binary is for local development only; never use its defaults in a real
environment. In production, create users through your own admin process.

## Installation

### Prerequisites

- Rust 1.100.1 + Cargo (auto-installed by `rustup` from `rust-toolchain.toml`)
- Docker + Docker Compose (for local PostgreSQL 16)
- `cargo install cargo-llvm-cov` for coverage

### Build & setup

```bash
cargo build --release
docker compose up -d db
cargo run                            # or: docker compose up --build
```

### Configuration

| Variable | Default | Purpose |
|---|---|---|
| `DATABASE_URL` | `postgres://pocket:pocket@localhost:5432/pocket_money` | PostgreSQL connection (secret) |
| `JWT_SECRET` | `dev-only-change-me` | HS256 signing key; ≥32 bytes in real use (secret) |
| `BIND_ADDR` | `0.0.0.0:3000` | HTTP listen address |
| `ACCESS_TOKEN_TTL_SECS` | `900` | Access-token lifetime |
| `REFRESH_TOKEN_TTL_SECS` | `2592000` | Refresh-token lifetime (30 days) |
| `SUPPORTED_API_MAJOR` | `1` | Pinned API major; mismatch is rejected |
| `RUST_LOG` | `info` | Structured log filter |
| `LOG_FORMAT` | `json` | `json` or `pretty` |
| `SEED_EMAIL` | `parent@example.test` | Dev seed login email |
| `SEED_PASSWORD` | `password123` | Dev seed password (hashed before storage) |

Secrets come only from env; `.env` is gitignored and CI secrets supply values.
`DATABASE_URL` and `JWT_SECRET` **MUST** be overridden outside dev.

## Usage / API

JSON over HTTPS, base path `/v1`. Machine-readable contract:
[`docs/openapi.json`](docs/openapi.json) (served at `GET /v1/openapi.json`).
Full binding rules: [AGENTS.md §9](AGENTS.md#9-interface--api-contract-rules).

| Flow | Method / path | Scope | Notes |
|---|---|---|---|
| Sign in | `POST /v1/auth/login` | public | Returns access + refresh tokens |
| Refresh | `POST /v1/auth/refresh` | public | New access token |
| Logout | `POST /v1/auth/logout` | authenticated | Client discards tokens |
| List / create children | `GET,POST /v1/children` | parent | Family-scoped |
| List / define allowances | `GET,POST /v1/children/:id/allowances` | parent | One active per child |
| Update allowance | `PATCH /v1/allowances/:id` | parent | Requires `If-Match` |
| Balance | `GET /v1/children/:id/balance?as_of=YYYY-MM-DD` | parent | `accrued`, `paid_out`, `available` |
| List / record payouts | `GET,POST /v1/children/:id/payouts` | parent | Overdraw → `validation` error |
| List chores | `GET /v1/chores` | parent/child | Filtered by family/child |
| Claim / approve / pay | `PATCH /v1/chores/:id` | child/parent/system | `If-Match` + status graph |
| List ledger | `GET /v1/children/:id/ledger` | parent | Append-only entries |
| Health | `GET /health`, `GET /health/ready` | public | Probes |
| OpenAPI | `GET /v1/openapi.json` | public | Contract artifact |

```bash
# example
curl -sS http://localhost:3000/v1/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"parent@example.test","password":"correct horse battery staple"}'
# then: Authorization: Bearer <access_token>
# mutation: If-Match: "v3"   (ETag from the GET response)
```

Errors are uniform and safe:
`{"error":{"kind":"validation|notFound|auth|conflict|internal","message":"…"}}`.
A stale `If-Match` yields `412` (`conflict`); a missing one yields `400`.

## Data model

`Child`, `Allowance`, `Payout`, `Chore`, and append-only `LedgerEntry`.
Allowance accrues in whole weekly/monthly periods from its start date;
available balance = accrued − payouts. Amounts are integer minor units with ISO
4217 codes. Timestamps are UTC / RFC 3339. Binding rules:
[AGENTS.md §7](AGENTS.md#7-data-model-binding).

## Storage and backup

PostgreSQL 16 is authoritative; schema is owned exclusively by
[`migrations/`](migrations/) and applied at startup. Mutations are transactional
with a version check. Backups: schedule `pg_dump -Fc` to durable storage, keep
7 daily + 4 weekly copies, and run a restore drill in CI:

```bash
pg_dump -Fc "$DATABASE_URL" > backup.dump
pg_restore --clean --if-exists -d "$RESTORE_URL" backup.dump
```

The client's on-device store is authoritative only in its EPIC-1; afterwards it
is a disposable cache with "Resync". Binding rules:
[AGENTS.md §10](AGENTS.md#10-storage-rules).

## Security

Argon2id password hashing, HS256 JWTs with short-lived access + long-lived
refresh tokens (hashed at rest), deny-unknown-fields input validation,
version-checked writes, safe uniform errors, and no secrets/PII in logs. Serve
only behind HTTPS/TLS 1.2+ at the edge; certificate pinning is deferred
(ADR-0010). Binding checklist: [AGENTS.md §11](AGENTS.md#11-security-rules).

## Development

Binding rules: [AGENTS.md](AGENTS.md) · diagrams:
[ARCHITECTURE.md](ARCHITECTURE.md) · status: [TASKS.md](TASKS.md) ·
contribution process: [CONTRIBUTING.md](CONTRIBUTING.md) · decisions:
[docs/adr](docs/adr).

```bash
./scripts/check-base.sh      # start & end of an agent session; report the diff
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
cargo fmt -- --check
cargo llvm-cov --all-targets
./scripts/ci-local.sh
```

## Releases

Versions follow SemVer and match `Cargo.toml`; each release has an annotated
`vX.Y.Z` tag and a dated section in [CHANGELOG.md](CHANGELOG.md). Current
release: **unreleased (v0.1.0 planned)**.

## License

MIT — see [LICENSE](LICENSE) ([ADR-0005](docs/adr/0005-standards-profile.md)).
