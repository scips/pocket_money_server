# Contributing

Thanks for helping build `pocket_money_server`.

## Ground rules

- Read [AGENTS.md](AGENTS.md) first. Precedence: cited standards > AGENTS.md >
  convenience. Status lives only in [TASKS.md](TASKS.md).
- Every behavior change or bug fix is **test-first**: failing test, minimal
  implementation, refactor — in the same PR.
- New decisions go: discussion → ADR in `docs/adr/` → AGENTS.md §16 → README if
  user-visible → implementation.
- Interface changes MUST update `docs/openapi.json` in the same PR (ADR-0008).

## Before opening a PR

```bash
./scripts/check-base.sh        # run at session start and end; paste the diff
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
cargo llvm-cov --all-targets
cargo build --release
cargo doc --no-deps
```

All gates must be green. Add a dated `CHANGELOG.md` entry for user-visible
change (or state in the PR why not), keep commits small, and justify any new
dependency in the PR description (§13).

## Security

Never commit secrets, real tokens, or personal data. Do not log raw database
errors, credential values, or JWTs. Run the §11 checklist for any new surface.
Report vulnerabilities privately to the maintainer, not in a public issue.
