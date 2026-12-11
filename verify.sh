#!/bin/sh
# verify.sh — qwenchip-8 repo gate: format check + build + tests + lint.
#
# POSIX sh (runs under dash). See TOOLS.md for tool versions and gotchas.
#
# Per GOAL.md the project is a Rust cargo workspace: chip8-core (lib, no I/O)
# + chip8-cli (bin) — a CHIP-8 emulator. This script is the single
# verification entrypoint; it mirrors the CI steps GOAL.md's "Done means"
# requires (build, tests, clippy, fmt).
#
# Exit codes:
#   0         every check passed
#   non-zero  cargo missing, workspace not bootstrapped (no Cargo.toml), or
#             any fmt / build / test / clippy check failed
set -eu

cd "$(dirname "$0")"

say()  { printf '== %s\n' "$*"; }
fail() { printf 'verify.sh: FAIL: %s\n' "$*" >&2; exit 1; }

# rustup shims live in ~/.cargo/bin; non-interactive shells may lack it on PATH.
if ! command -v cargo >/dev/null 2>&1 && [ -x "${HOME:-}/.cargo/bin/cargo" ]; then
    PATH="${HOME:-}/.cargo/bin:$PATH"
    export PATH
fi

say "Toolchain"
command -v cargo >/dev/null 2>&1 || fail "cargo not found on PATH (need a rustup stable toolchain; see TOOLS.md)"
cargo --version
rustc --version

# Fail closed: with no Cargo.toml there is nothing to build or test, and a gate
# must not claim success without running the checks. This is the expected
# result on the fresh bootstrap branch, not a tooling failure (see TOOLS.md).
[ -f Cargo.toml ] || fail "no Cargo.toml — the chip8-core + chip8-cli workspace (GOAL.md) is not bootstrapped yet; nothing to verify"

say "Format check (cargo fmt --all -- --check)"
cargo fmt --all -- --check

say "Build (cargo build --workspace --all-targets)"
cargo build --workspace --all-targets

say "Tests (cargo test --workspace)"
cargo test --workspace

say "Lint (cargo clippy --workspace --all-targets -- -D warnings)"
cargo clippy --workspace --all-targets -- -D warnings

say "PASS: fmt, build, tests, clippy"