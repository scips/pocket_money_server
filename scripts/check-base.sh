#!/usr/bin/env bash
# Integrity snapshot: run at the start and end of an agent session.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== toolchain =="
rustc --version
cargo --version

echo "== format =="
cargo fmt -- --check

echo "== lint =="
cargo clippy --all-targets -- -D warnings

echo "== tests =="
cargo test --all-targets

echo "== working tree =="
if command -v git >/dev/null 2>&1 && git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  git status --short
else
  echo "(not a git work tree — no status available)"
fi
