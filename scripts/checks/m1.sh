#!/bin/sh
# M1 check: cargo build --workspace AND ./verify.sh must both exit 0, and verify.sh
# must print its "== PASS: format, build, tests, clippy, evidence ratchet" line.
# Fail-proof (seen once, 2026-12-10, NOTES.md): run on a repo clone with a
# deliberately broken source file -> "FAIL: cargo build --workspace exited nonzero"
# exit 1. Writes .git/openloop-evidence/{m1.build.txt,m1.verify.txt,m1.txt}
# (overwrite; no .ppm — M1 has no frame).
set -eu
cd "$(dirname "$0")/../.."

EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"

fail() {
    printf 'FAIL: %s\n' "$1" >&2
    {
        echo "m1: cargo build --workspace + ./verify.sh"
        echo "result: $1"
        date -u +"%Y-%m-%dT%H:%M:%SZ"
    } > "$EV/m1.txt"
    exit 1
}

cargo build --workspace >"$EV/m1.build.txt" 2>&1 ||
    fail "cargo build --workspace exited nonzero (see m1.build.txt)"

./verify.sh >"$EV/m1.verify.txt" 2>&1 ||
    fail "./verify.sh exited nonzero (see m1.verify.txt)"

grep -q "^== PASS: format, build, tests, clippy" "$EV/m1.verify.txt" ||
    fail "verify.sh printed no PASS line"

{
    echo "m1: cargo build --workspace + ./verify.sh"
    echo "build: exit 0 — $(tail -1 "$EV/m1.build.txt")"
    echo "verify: $(grep '^== PASS' "$EV/m1.verify.txt")"
    date -u +"%Y-%m-%dT%H:%M:%SZ"
} > "$EV/m1.txt"

echo "OK: m1 — cargo build --workspace and ./verify.sh both exit 0"