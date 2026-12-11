#!/bin/sh
# M4 — evidence gate exists and ratchets (ACCEPTANCE.md M4).
# scripts/evidence.sh runs the CLI headless on known input and fails below
# evidence.min (raise-only); verify.sh must print the evidence ratchet PASS
# line. Spot check: with a temporarily higher evidence.min the script must
# exit non-zero (the gate must be able to fail).
set -eu
cd "$(dirname "$0")/../.."

sh scripts/evidence.sh

OUT=/tmp/opencode/m4-verify.txt
mkdir -p /tmp/opencode
./verify.sh >"$OUT" 2>&1 || { echo "m4: verify.sh failed" >&2; cat "$OUT" >&2; exit 1; }
grep -q "PASS: format, build, tests, clippy, evidence ratchet" "$OUT" || {
    echo "m4: verify.sh PASS line lacks ', evidence ratchet'" >&2
    tail -5 "$OUT" >&2
    exit 1
}
echo "m4: verify.sh prints the evidence ratchet PASS line"

# Raise-only spot check: temporarily raise the floor, evidence.sh must fail.
MIN_FILE=evidence.min
orig=$(cat "$MIN_FILE")
trap 'printf "%s" "$orig" > "$MIN_FILE"' EXIT
printf "%s" "$((orig + 1000000))" >"$MIN_FILE"
if sh scripts/evidence.sh >/dev/null 2>&1; then
    echo "m4: raise-only broken: evidence.sh passed with evidence.min raised" >&2
    exit 1
fi
echo "m4: raise-only spot check: evidence.sh fails above the floor"
echo "m4: PASS"