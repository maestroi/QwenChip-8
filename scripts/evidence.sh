#!/bin/sh
# Minimal evidence (Phase 0 skeleton): run the CLI headless on a known ROM and
# record frame.ppm + evidence.txt into .git/openloop-evidence/. Fails if the
# CLI fails, the PPM is not exactly the documented 6157 bytes (13-byte P6
# header for 64x32 + 64*32*3 pixel bytes), or the frame is solid blank
# (non-zero bytes below evidence.min — a raise-only floor, M4: 1500 against
# the logo frame's measured 1573 non-zero bytes; never lower it). Never
# record a golden from our own output beyond this floor: M2 compares against
# the suite's reference picture.
set -eu
cd "$(dirname "$0")/.."

EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
BIN=./target/debug/chip8-cli
[ -x "$BIN" ] || { echo "evidence: $BIN missing — run cargo build --workspace" >&2; exit 1; }

if ! "$BIN" --frames 30 --screenshot "$EV/frame.ppm" roms/1-chip8-logo.ch8 >"$EV/evidence.txt" 2>&1; then
    echo "evidence: CLI failed on roms/1-chip8-logo.ch8:" >&2
    cat "$EV/evidence.txt" >&2
    exit 1
fi

SIZE=$(stat -c %s "$EV/frame.ppm")
if [ "$SIZE" -ne 6157 ]; then
    echo "evidence: frame.ppm is $SIZE bytes; exact P6 64x32 needs 6157" >&2
    exit 1
fi

NONZERO=$(tr -d '\000' <"$EV/frame.ppm" | wc -c)
MIN=$(cat evidence.min 2>/dev/null || echo 1)
if [ "$NONZERO" -lt "$MIN" ]; then
    echo "evidence: frame has $NONZERO non-zero bytes < evidence.min $MIN (solid blank?)" >&2
    exit 1
fi

{
    echo "check: skeleton headless logo frame"
    echo "rom: roms/1-chip8-logo.ch8  frames: 30"
    echo "frame.ppm: $SIZE bytes (13-byte P6 header + 64*32*3)"
    echo "non-zero bytes: $NONZERO (evidence.min $MIN)"
} >>"$EV/evidence.txt"
echo "evidence: ok ($SIZE bytes, $NONZERO non-zero)"