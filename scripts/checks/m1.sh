#!/bin/sh
# m1.sh — ACCEPTANCE M1 check: `cargo build --workspace` exits 0 and the
# `chip8-cli` binary exists at target/debug/chip8-cli (nothing on screen yet).
# Exit 0 = M1 met; exit 1 = build failed or binary missing. POSIX sh (dash).
cd "$(dirname "$0")/../.." || exit 1

if ! cargo build --workspace; then
    echo "m1.sh: FAIL: cargo build --workspace failed" >&2
    exit 1
fi

bin=target/debug/chip8-cli
if [ ! -x "$bin" ]; then
    echo "m1.sh: FAIL: $bin does not exist after the build" >&2
    exit 1
fi

echo "m1.sh: PASS — cargo build ok, $bin exists ($(wc -c < "$bin") bytes)"
