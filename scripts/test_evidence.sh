#!/bin/sh
# test_evidence.sh — TDD test for scripts/evidence.sh v0 (PLAN.md Phase 0a).
# Asserts the new behaviour with exact values, not "exit 0":
#   - evidence.sh exits 0 and writes per-check + aggregate files into
#     $(git rev-parse --git-dir)/openloop-evidence/
#   - evidence.min ratchets to exactly 6157 (the documented all-black P6:
#     13-byte "P6\n64 32\n255\n" header + 6144 zero pixel bytes)
#   - cls-frame.ppm is byte-identical to that documented reference stream
#   - frame.ppm + evidence.txt exist and evidence.txt reports PASS
# POSIX sh (dash). Exit 0 = all assertions hold.
set -u

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo" || exit 1
evdir="$(git rev-parse --git-dir)/openloop-evidence"
tmp=$(mktemp -d /tmp/opencode/evtest.XXXXXX) || exit 1

fail() { echo "test_evidence.sh: FAIL: $1"; rm -rf "$tmp"; exit 1; }

# 1. The script runs and exits 0.
sh scripts/evidence.sh > "$tmp/run.log" 2>&1 || fail "scripts/evidence.sh exited non-zero (see run.log)"

# 2. evidence.min exists and equals exactly 6157 (raise-never-lower floor).
[ -f "$evdir/evidence.min" ] || fail "evidence.min not written"
[ "$(cat "$evdir/evidence.min")" = "6157" ] || fail "evidence.min is '$(cat "$evdir/evidence.min")', expected 6157"

# 3. The saved frame is byte-identical to the documented all-black stream
#    (Netpbm P6 header + 6144 zero bytes — constructed, not our output).
{ printf 'P6\n64 32\n255\n'; head -c 6144 /dev/zero; } > "$tmp/expected.ppm"
[ -f "$evdir/cls-frame.ppm" ] || fail "cls-frame.ppm not written"
cmp "$evdir/cls-frame.ppm" "$tmp/expected.ppm" || fail "cls-frame.ppm differs from the documented all-black reference"
cmp "$evdir/cls-frame.ref.ppm" "$tmp/expected.ppm" || fail "cls-frame.ref.ppm differs from the documented all-black reference"

# 4. Aggregate files exist; evidence.txt reports PASS for cls-frame.
[ -f "$evdir/frame.ppm" ] || fail "aggregate frame.ppm not written"
[ -f "$evdir/evidence.txt" ] || fail "aggregate evidence.txt not written"
grep -q 'cls-frame: PASS' "$evdir/evidence.txt" || fail "evidence.txt does not report 'cls-frame: PASS'"

rm -rf "$tmp"
echo "test_evidence.sh: PASS — evidence.sh v0 wrote cls-frame/frame/evidence artifacts, evidence.min=6157"
exit 0
