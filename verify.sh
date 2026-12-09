#!/bin/sh
# verify.sh - build, test, lint this repo (Rust cargo workspace; see TOOLS.md / GOAL.md).
set -e
cd "$(dirname "$0")"

command -v cargo >/dev/null 2>&1 || {
  echo "verify: cargo not found - Rust toolchain required (see TOOLS.md)" >&2
  exit 1
}

if [ ! -f Cargo.toml ]; then
  echo "verify: no Cargo.toml yet - bootstrap state, nothing to build or test"
  exit 0
fi

echo "== build =="
cargo build --workspace

echo "== test =="
cargo test --workspace

echo "== clippy =="
cargo clippy --workspace --all-targets --quiet -- -D warnings

echo "== fmt =="
cargo fmt --all --check

if [ -x scripts/evidence.sh ]; then
  echo "== evidence =="
  scripts/evidence.sh
fi

echo "verify: OK"