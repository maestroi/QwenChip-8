#!/bin/sh
# M6 — Br8kout alive headless (ACCEPTANCE.md M6, proxy for the human check).
# On top of M5's paddle proof: successive headless frames differ over time —
# the ball moves, the game is alive.
set -eu
cd "$(dirname "$0")/../.."

sh scripts/checks/m5.sh

BIN=./target/debug/chip8-cli
EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"

"$BIN" --frames 30 --screenshot "$EV/m6-f30.ppm" roms/br8kout.ch8 >/dev/null
"$BIN" --frames 60 --screenshot "$EV/m6-f60.ppm" roms/br8kout.ch8 >/dev/null
"$BIN" --frames 90 --screenshot "$EV/m6-f90.ppm" roms/br8kout.ch8 >/dev/null

if cmp -s "$EV/m6-f30.ppm" "$EV/m6-f60.ppm" || cmp -s "$EV/m6-f60.ppm" "$EV/m6-f90.ppm"; then
    echo "m6: frames identical at 30/60/90 — the game is not alive (ball not moving)" >&2
    exit 1
fi
echo "m6: frames at 30, 60 and 90 all differ — Br8kout is alive headless"
echo "m6: PASS"