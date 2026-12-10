#!/bin/sh
# run.sh — milestone check runner (PLAN.md Phase 0).
#
# Executes every scripts/checks/m*.sh next to this script, prints "Mn: PASS|FAIL"
# per check (n from the filename m<n>.sh), and keeps known-open.txt (one milestone
# token per line, e.g. "M3"; '#' comments ignored) listing milestones not yet met.
#
# Exit codes:
#   0  every check passed, or every failing check is listed in known-open.txt,
#      or there are no m*.sh checks at all (nothing to measure yet — said aloud)
#   1  at least one check failed and is NOT in known-open.txt
#
# POSIX sh (dash): no [[, no arrays, no local.
cd "$(dirname "$0")" || exit 1

# known-open.txt is the runner's ledger: create it on first run so it is visible.
[ -f known-open.txt ] || : > known-open.txt

fail=0
count=0
for script in m*.sh; do
    # dash leaves the pattern literal when nothing matches; skip that.
    [ -e "$script" ] || continue
    count=$((count + 1))
    name=$(printf '%s\n' "$script" | sed 's/^m\([0-9]\+\)\.sh$/M\1/')
    if sh "$script"; then
        echo "$name: PASS"
    else
        echo "$name: FAIL"
        if grep -q "^$name\$" known-open.txt; then
            echo "$name: known-open — not yet met, does not block"
        else
            echo "$name: FAIL — not in known-open.txt" >&2
            fail=1
        fi
    fi
done

if [ "$count" -eq 0 ]; then
    echo "run.sh: no m*.sh checks found — nothing to measure yet"
    exit 0
fi

if [ "$fail" -eq 0 ]; then
    echo "run.sh: OK — $count check(s) run, no unlisted failure"
    exit 0
fi

echo "run.sh: FAIL — failing check(s) not listed in known-open.txt" >&2
exit 1
