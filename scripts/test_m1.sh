#!/bin/sh
# test_m1.sh — TDD test for scripts/checks/m1.sh (PLAN.md Phase 0, ACCEPTANCE M1).
# Asserts exact behaviour, not "exit 0":
#   - m1.sh exists
#   - in the real repo: cargo build succeeds and target/debug/chip8-cli exists -> exit 0, PASS
#   - in a sandbox with no Cargo.toml: cargo build fails -> exit 1, FAIL (can-fail proof)
# POSIX sh (dash). Exit 0 = all assertions hold.
set -u

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo" || exit 1

tmp=$(mktemp -d /tmp/opencode/m1test.XXXXXX) || exit 1
fail() { echo "test_m1.sh: FAIL: $1"; rm -rf "$tmp"; exit 1; }

# 1. The check exists in the repo.
[ -f scripts/checks/m1.sh ] || fail "scripts/checks/m1.sh does not exist"

# 2. Real repo: M1 is met — build succeeds, binary exists, exit 0 with a PASS line.
sh scripts/checks/m1.sh > "$tmp/out.txt" 2>&1
rc=$?
[ "$rc" -eq 0 ] || fail "m1.sh exited $rc in the real repo; expected 0 (binary is built)"
grep -q 'PASS' "$tmp/out.txt" || fail "m1.sh did not print PASS in the real repo"
grep -q 'target/debug/chip8-cli' "$tmp/out.txt" || fail "m1.sh output does not name the binary"
[ -x target/debug/chip8-cli ] || fail "target/debug/chip8-cli missing after m1.sh"

# 3. Sandbox copy (no Cargo.toml at its root): cargo build fails -> exit 1, FAIL.
sb="$tmp/sandbox"
mkdir -p "$sb/scripts/checks"
cp scripts/checks/m1.sh "$sb/scripts/checks/m1.sh"
( cd "$sb" && sh scripts/checks/m1.sh ) > "$tmp/out2.txt" 2>&1
rc=$?
[ "$rc" -eq 1 ] || fail "m1.sh exited $rc in a sandbox with no Cargo.toml; expected 1"
grep -q 'FAIL' "$tmp/out2.txt" || fail "m1.sh did not print FAIL in the broken sandbox"

rm -rf "$tmp"
echo "test_m1.sh: PASS — m1.sh passes on the built repo and fails where cargo build fails"
exit 0
