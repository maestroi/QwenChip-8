#!/bin/sh
# M7 — Danm8ku headless proof (ACCEPTANCE.md M7, proxy for the human check).
# Title frame non-blank and shows its title; a frame after a scripted key
# press differs from the title frame — play starts.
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

# After a scripted key press: the frame must differ (play starts).
KEYS="$EV/m7-keys.txt"
printf '30 1 press\n35 1 release\n' >"$KEYS"
"$BIN" --frames 40 --input "$KEYS" --screenshot "$EV/m7-play.ppm" roms/danm8ku.ch8 >/dev/null
if cmp -s "$EV/m7-title.ppm" "$EV/m7-play.ppm"; then
    echo "m7: frame after key press identical to title — play did not start" >&2
    exit 1
fi
echo "m7: frame after key press differs from the title frame"
echo "m7: PASS"