#!/usr/bin/env bash
# Local mirror of the CI gates. All must pass before merge.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
# Coverage scope (ADR-0011): PostgreSQL adapters, env config, and startup
# wiring are exercised by the DB integration tests in CI, not by unit tests.
cargo llvm-cov --all-targets \
  --ignore-filename-regex '(src/infrastructure/postgres/|src/config/|src/main\.rs|src/bin/|tests/postgres\.rs)' \
  --fail-under-lines 80
cargo build --release
cargo doc --no-deps

echo "all CI gates passed"
