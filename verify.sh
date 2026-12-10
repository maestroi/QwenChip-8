#!/bin/sh
# verify.sh — build + test + lint gate for qwenchip-8 (CHIP-8 emulator in Rust).
# Per GOAL.md: cargo workspace chip8-core (lib) + chip8-cli (bin).
# Exits 0 only if everything passes; non-zero on any failure, including
# "project not bootstrapped yet". See TOOLS.md for the full toolchain notes.
set -eu

cd "$(dirname "$0")"

say() { printf '== %s\n' "$*"; }
fail() { printf 'FAIL: %s\n' "$*" >&2; exit 1; }

# Toolchain: rustup shims live in ~/.cargo/bin; non-interactive shells may lack it.
if ! command -v cargo >/dev/null 2>&1 && [ -x "$HOME/.cargo/bin/cargo" ]; then
    PATH="$HOME/.cargo/bin:$PATH"
    export PATH
fi

say "Toolchain"
command -v cargo >/dev/null 2>&1 || fail "cargo not found (need a rustup toolchain; see TOOLS.md)"
cargo --version
rustc --version

[ -f Cargo.toml ] || fail "no Cargo.toml — the workspace (chip8-core + chip8-cli per GOAL.md) has not been bootstrapped yet"

say "Format check (cargo fmt)"
cargo fmt --all -- --check

say "Build (cargo build --workspace)"
cargo build --workspace

say "Tests (cargo test --workspace)"
cargo test --workspace

say "Lint (cargo clippy, warnings are errors)"
cargo clippy --workspace --all-targets -- -D warnings

# GOAL.md evidence rule: once scripts/evidence.sh exists it runs the program on known
# input and ratchets the result (see GOAL.md / TOOLS.md). Never skip it once present.
if [ -f scripts/evidence.sh ]; then
    say "Evidence ratchet (scripts/evidence.sh)"
    sh scripts/evidence.sh
fi

say "PASS: format, build, tests, clippy$( [ -f scripts/evidence.sh ] && printf ', evidence ratchet' )"