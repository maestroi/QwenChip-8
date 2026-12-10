#!/bin/sh
# test_run_checks.sh — TDD test for scripts/checks/run.sh (PLAN.md Phase 0).
# Asserts the runner's behaviour with exact values, not "exit 0":
#   - run.sh exists and prints "Mn: PASS" / "Mn: FAIL" per m*.sh check
#   - a failing check NOT in known-open.txt  -> exit 1
#   - a failing check listed in known-open.txt -> exit 0, still reported FAIL
#   - known-open.txt is auto-created when absent
#   - an empty checks dir (no m*.sh) -> exit 0 with a "no checks" message
# POSIX sh (dash). Exit 0 = all assertions hold.
set -u

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo" || exit 1

tmp=$(mktemp -d /tmp/opencode/runtest.XXXXXX) || exit 1
fail() { echo "test_run_checks.sh: FAIL: $1"; rm -rf "$tmp"; exit 1; }

# 1. The runner exists in the repo.
[ -f scripts/checks/run.sh ] || fail "scripts/checks/run.sh does not exist"

# 2. Sandbox: fake checks; exact output lines and exit-code semantics.
sb="$tmp/checks"
mkdir -p "$sb"
cp scripts/checks/run.sh "$sb/run.sh"
printf '#!/bin/sh\nexit 0\n' > "$sb/m1.sh"
printf '#!/bin/sh\nexit 1\n' > "$sb/m2.sh"
chmod +x "$sb/m1.sh" "$sb/m2.sh"

sh "$sb/run.sh" > "$tmp/out1.txt" 2>&1
rc=$?
grep -q '^M1: PASS$' "$tmp/out1.txt" || fail "run.sh did not print 'M1: PASS' for the passing check"
grep -q '^M2: FAIL$' "$tmp/out1.txt" || fail "run.sh did not print 'M2: FAIL' for the failing check"
[ "$rc" -eq 1 ] || fail "run.sh exited $rc with a failing check absent from known-open; expected 1"

# 3. known-open.txt hides M2 -> exit 0, but M2 is still reported FAIL.
printf 'M2\n' > "$sb/known-open.txt"
sh "$sb/run.sh" > "$tmp/out2.txt" 2>&1
rc=$?
[ "$rc" -eq 0 ] || fail "run.sh exited $rc with M2 in known-open; expected 0"
grep -q '^M2: FAIL$' "$tmp/out2.txt" || fail "M2 not reported FAIL while listed in known-open"

# 4. known-open.txt is auto-created when absent.
rm "$sb/known-open.txt"
sh "$sb/run.sh" > /dev/null 2>&1
[ -f "$sb/known-open.txt" ] || fail "run.sh did not create known-open.txt when absent"

# 5. No m*.sh files at all -> exit 0 and say so (nothing silently passes as a win).
empty="$tmp/empty"
mkdir -p "$empty"
cp scripts/checks/run.sh "$empty/run.sh"
sh "$empty/run.sh" > "$tmp/out3.txt" 2>&1
rc=$?
[ "$rc" -eq 0 ] || fail "run.sh exited $rc on an empty checks dir; expected 0"
grep -qi 'no .*check' "$tmp/out3.txt" || fail "run.sh did not report that no checks were found"

rm -rf "$tmp"
echo "test_run_checks.sh: PASS — run.sh prints Mn PASS/FAIL, known-open gates exit code, empty dir exits 0"
exit 0
