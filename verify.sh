#!/bin/sh
# verify.sh — qwenchip-8 repo gate: build + tests + lint (+ evidence ratchet).
#
# POSIX sh (runs under dash). See TOOLS.md for tool versions and gotchas.
#
# Exit codes:
#   0         all checks passed, OR the Rust workspace is not bootstrapped yet
#             (fresh repo: there is nothing to build or test — not a failure)
#   non-zero  a build/test/lint/evidence check failed, or cargo is missing
set -e

cd "$(dirname "$0")"

if ! command -v cargo >/dev/null 2>&1; then
    echo "verify.sh: FAIL: cargo not on PATH (need the Rust toolchain; see TOOLS.md)" >&2
    exit 1
fi

if [ ! -f Cargo.toml ]; then
    echo "verify.sh: no Cargo.toml yet — Rust workspace not bootstrapped; nothing to build or test."
    echo "verify.sh: OK (bootstrap state; real checks activate once the workspace exists)"
    exit 0
fi

echo "== cargo build --workspace --all-targets =="
cargo build --workspace --all-targets

echo "== cargo test --workspace =="
cargo test --workspace

echo "== cargo fmt --all -- --check =="
cargo fmt --all -- --check

echo "== cargo clippy --workspace --all-targets -- -D warnings =="
cargo clippy --workspace --all-targets -- -D warnings

# GOAL.md: the evidence ratchet must run from verify.sh once it exists.
if [ -f scripts/evidence.sh ]; then
    echo "== scripts/evidence.sh =="
    sh scripts/evidence.sh
fi

echo "verify.sh: OK — build, tests, fmt and clippy all passed"
