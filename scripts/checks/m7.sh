#!/bin/sh
# M7 — Danm8ku headless proof (ACCEPTANCE.md M7, proxy for the human check).
# Title frame non-blank; then the SAME frame count is run with and without
# --input and the frames must differ — scripted input changes observed
# behaviour (GOAL.md success item 3). Comparing mismatched frame counts would
# only see the title animation (QA false-green, 2026-12-11).
set -eu
cd "$(dirname "$0")/../.."

BIN=./target/debug/chip8-cli
EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
[ -x "$BIN" ] || { echo "m7: $BIN missing — run cargo build --workspace" >&2; exit 1; }

# Title frame (no input): non-blank.
"$BIN" --frames 10 --screenshot "$EV/m7-title.ppm" roms/danm8ku.ch8 >/dev/null
SIZE=$(stat -c %s "$EV/m7-title.ppm")
[ "$SIZE" -eq 6157 ] || { echo "m7: title frame is $SIZE bytes; need 6157" >&2; exit 1; }
NONZERO=$(tr -d '\000' <"$EV/m7-title.ppm" | wc -c)
[ "$NONZERO" -gt 100 ] || { echo "m7: title frame blank ($NONZERO non-zero bytes)" >&2; exit 1; }

# Scripted input must change the frame at MATCHED frame counts. danm8ku's
# start/gameplay chain reads keys 5/7/8/9 (ExA1/Ex9E) and wants press+release;
# key 1 is inert. M7_KEYS_FILE overrides the script so tests/test_m7_input.py
# can prove this check fails on inert input.
if [ -n "${M7_KEYS_FILE:-}" ]; then
    KEYS="$M7_KEYS_FILE"
    [ -f "$KEYS" ] || { echo "m7: M7_KEYS_FILE $KEYS not found" >&2; exit 1; }
else
    KEYS="$EV/m7-keys.txt"
    printf '100 5 press\n110 5 release\n' >"$KEYS"
fi
FRAMES=600
"$BIN" --frames "$FRAMES" --screenshot "$EV/m7-nokey.ppm" roms/danm8ku.ch8 >/dev/null
"$BIN" --frames "$FRAMES" --input "$KEYS" --screenshot "$EV/m7-play.ppm" roms/danm8ku.ch8 >/dev/null
if cmp -s "$EV/m7-nokey.ppm" "$EV/m7-play.ppm"; then
    echo "m7: $FRAMES-frame run with scripted input identical to no-input — input inert" >&2
    exit 1
fi
echo "m7: input changes the frame at matched frame counts ($FRAMES)"
echo "m7: PASS"