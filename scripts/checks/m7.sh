#!/bin/sh
# M7 check: the evidence ratchet is real, not decorative.
# 1) sh scripts/evidence.sh must pass at the current floor (evidence.min) and print OK.
# 2) Fail proof: temporarily move evidence.min PAST the measured value — evidence.sh
#    must then FAIL (evidence.sh fails when pixel-match < min, so the floor must be
#    RAISED, not lowered; the PLAN item's "lower" wording was a slip — CHECKS.md's
#    "moved past the measured value" is the correct direction). The original floor is
#    restored via trap even on interruption, then evidence.sh is re-run so the
#    evidence files hold the passing state (LESSONS.md rule).
# Writes .git/openloop-evidence/m7.txt (overwrite).
set -eu
cd "$(dirname "$0")/../.."

EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
[ -f evidence.min ] || { echo "FAIL: evidence.min missing" >&2; exit 1; }

# 1) The ratchet holds at the committed floor.
sh scripts/evidence.sh || { echo "FAIL: evidence.sh failed at the current floor" >&2; exit 1; }
echo OK

# 2) Prove the ratchet bites: raise the floor above the measured value.
ORIG=$(cat evidence.min)
trap 'printf "%s\n" "$ORIG" > evidence.min' EXIT INT TERM HUP
printf "99.99\n" > evidence.min
if sh scripts/evidence.sh >"$EV/m7.fail.txt" 2>&1; then
    echo "FAIL: ratchet is decorative — evidence.sh passed with floor 99.99" >&2
    exit 1
fi
grep -q "^FAIL:" "$EV/m7.fail.txt" || { echo "FAIL: expected a FAIL line from evidence.sh" >&2; exit 1; }
printf "%s\n" "$ORIG" > evidence.min
trap - EXIT INT TERM HUP

# Restore the passing state in the evidence files (evidence.sh just wrote a FAIL report).
sh scripts/evidence.sh >/dev/null || { echo "FAIL: evidence.sh failed after restore" >&2; exit 1; }

{
    echo "m7: evidence ratchet check (scripts/evidence.sh vs evidence.min)"
    echo "floor: $ORIG (restored after fail proof)"
    echo "pass: evidence.sh at floor $ORIG -> OK"
    echo "fail proof: floor raised to 99.99 -> $(head -1 "$EV/m7.fail.txt")"
    date -u +"%Y-%m-%dT%H:%M:%SZ"
} > "$EV/m7.txt"

echo "OK: m7 — ratchet holds at $ORIG and fails when the floor is raised past the measured value"
