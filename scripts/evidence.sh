#!/bin/sh
# evidence.sh — evidence ratchet v0 (GOAL.md evidence rule, PLAN.md Phase 0a).
#
# Runs the headless CLI on a known input, saves the per-check frame/report
# (<check>.ppm, <check>.ref.ppm, <check>.txt) plus the aggregate frame.ppm /
# evidence.txt into $(git rev-parse --git-dir)/openloop-evidence/ (never
# committed), compares the frame against its reference byte-for-byte and
# ratchets evidence.min — the lowest accepted match count: raised when a
# check improves, never lowered; a regression exits non-zero.
#
# v0 check: cls-frame — a 2-byte CLS ROM (00E0) run headless must produce the
# documented all-black 64x32 P6 (Netpbm header + 6144 zero bytes). The
# reference stream is constructed from that documentation, never from our
# own output. Future checks (test-ROM frames vs recorded .ref.ppm) join the
# same pattern; a check with no recorded reference yet ratchets only.
#
# POSIX sh (dash): no [[, no arrays, no local. Exit: 0 = at/above ratchet.
set -u

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$repo" || exit 1

gitdir=$(git rev-parse --git-dir) || exit 1
evdir="$gitdir/openloop-evidence"
mkdir -p "$evdir" || exit 1

bin="target/debug/chip8-cli"
if [ ! -x "$bin" ]; then
    echo "evidence.sh: $bin missing — building"
    cargo build -p chip8-cli || exit 1
fi

tmp=$(mktemp -d /tmp/opencode/evidence.XXXXXX) || exit 1

# --- check: cls-frame -------------------------------------------------------
printf '\000\340' > "$tmp/cls.ch8"
{ printf 'P6\n64 32\n255\n'; head -c 6144 /dev/zero; } > "$evdir/cls-frame.ref.ppm"

"$bin" --frames 60 --screenshot "$evdir/cls-frame.ppm" "$tmp/cls.ch8" > "$tmp/cls-run.log" 2>&1
run_rc=$?

# Match metric: bytes identical to the reference (whole file: header + payload).
if [ "$run_rc" -ne 0 ] || [ ! -f "$evdir/cls-frame.ppm" ]; then
    matched=0
else
    ours_size=$(wc -c < "$evdir/cls-frame.ppm" 2>/dev/null || echo 0)
    ref_size=$(wc -c < "$evdir/cls-frame.ref.ppm")
    if [ "$ours_size" -ne "$ref_size" ]; then
        matched=0
    else
        diffs=$(cmp -l "$evdir/cls-frame.ppm" "$evdir/cls-frame.ref.ppm" 2>/dev/null | wc -l)
        matched=$((ref_size - diffs))
    fi
fi

# Ratchet: evidence.min holds the lowest accepted match count (raise, never lower).
minfile="$evdir/evidence.min"
min=0
if [ -f "$minfile" ]; then
    min=$(cat "$minfile")
fi
case "$min" in ''|*[!0-9]*) min=0 ;; esac

if [ "$matched" -lt "$min" ]; then
    status=FAIL
else
    status=PASS
    if [ "$matched" -gt "$min" ]; then
        printf '%s\n' "$matched" > "$minfile"
    fi
fi

{
    echo "check: cls-frame"
    echo "cmd: $bin --frames 60 --screenshot cls-frame.ppm <2-byte CLS ROM: 00 E0>"
    echo "reference: documented all-black P6 (Netpbm header + 6144 zero bytes), byte-for-byte"
    echo "cli exit: $run_rc"
    cat "$tmp/cls-run.log"
    echo "matched bytes: $matched / $(wc -c < "$evdir/cls-frame.ref.ppm")"
    echo "evidence.min: $min -> $status"
} > "$evdir/cls-frame.txt"

# --- aggregate --------------------------------------------------------------
if [ -f "$evdir/cls-frame.ppm" ]; then
    cp "$evdir/cls-frame.ppm" "$evdir/frame.ppm"
fi
{
    echo "evidence.txt — scripts/evidence.sh v0 ($(date -u '+%Y-%m-%dT%H:%M:%SZ'))"
    echo "gitdir: $gitdir"
    echo "cls-frame: $status (matched $matched bytes, evidence.min $min)"
    echo "ratchet: evidence.min=$min — raise, never lower"
    if [ "$status" = PASS ]; then
        echo "result: OK"
    else
        echo "result: FAIL — frame worse than evidence.min"
    fi
} > "$evdir/evidence.txt"

rm -rf "$tmp"
echo "evidence.sh: cls-frame: $status (matched $matched bytes, evidence.min=$min)"
if [ "$status" = PASS ]; then
    echo "evidence.sh: OK — evidence ratchet at $min"
    exit 0
fi
echo "evidence.sh: FAIL — cls-frame regression" >&2
exit 1
