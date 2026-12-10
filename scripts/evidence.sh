#!/bin/sh
# Evidence ratchet (GOAL.md / WS8): run the headless path on a known input,
# compare the frame against the committed UPSTREAM reference (never a golden
# from our own output), write .git/openloop-evidence/{frame.ppm,evidence.txt}
# and fail when the measured pixel-match is worse than evidence.min.
# Metric: binarize both frames by luminance (>= 128 = on) and count matching
# pixels out of 2048. The reference is the 12x-scaled 64x32 Timendus picture,
# reduced back to exactly 64x32 grayscale.
# Optional $1 overrides the reference path (used to prove the check can fail).
set -eu
cd "$(dirname "$0")/.."

EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
REF="${1:-tests/refs/ibm-logo.png}"
# A4a (2026-12-10): run the ROM the reference actually depicts. The old
# 1-chip8-logo.ch8 pairing was a WS8 stopgap: it only "passed" while every
# frame was blank (blank vs the reference's dark background = 82.96%).
# 2-ibm-logo.ch8 draws the IBM logo the reference shows, so the match is a
# real compare now (and the ratchet rose instead of being lowered).
ROM=roms/2-ibm-logo.ch8
FRAMES=1

command -v convert >/dev/null 2>&1 || { echo "FAIL: ImageMagick convert needed for the reference compare" >&2; exit 1; }
[ -f "$REF" ] || { echo "FAIL: reference $REF missing" >&2; exit 1; }
[ -f evidence.min ] || { echo "FAIL: evidence.min missing" >&2; exit 1; }

cargo run -q -p chip8-cli -- --frames "$FRAMES" --screenshot "$EV/frame.ppm" "$ROM" || exit 1

# Reference -> 64x32 grayscale luminance, one value per pixel (2048 lines).
# A10a (2026-12-10): -filter point is REQUIRED. The committed references are crisp
# 12x scales of a 64x32 screen (verified: every 12x12 block uniform, 2 colours),
# so the default resize filter interpolates and smears bright pixels into dark
# neighbours: ibm-logo.png reduced interpolated reports 349 "on" px vs the true
# 230 (33120 bright px / 144), inventing 119 phantom pixels — the "missing text
# line" that was never in the reference. Point sampling reproduces the exact
# 64x32 screen the upstream picture encodes.
convert "$REF" -filter point -resize 64x32! -colorspace Gray -depth 8 txt:- \
    | sed -nE 's/.*gray[ab]?\(([0-9]+).*/\1/p' > "$EV/evidence.ref.txt"
[ "$(wc -l < "$EV/evidence.ref.txt")" -eq 2048 ] || { echo "FAIL: reference did not reduce to 2048 pixels" >&2; exit 1; }

# Our P3 PPM: skip the 3 header lines, each pixel is 3 identical samples.
awk 'NR>3 {for (i = 1; i <= NF; i += 3) print ($i >= 128) ? 1 : 0}' "$EV/frame.ppm" > "$EV/frame.on"

PCT=$(paste "$EV/frame.on" "$EV/evidence.ref.txt" \
    | awk '{n++; f = $1; r = ($2 >= 128) ? 1 : 0; if (f == r) m++} END {printf "%.2f", 100 * m / n}')
MIN=$(cat evidence.min)

{
    echo "evidence: headless --frames $FRAMES $ROM"
    echo "reference: $REF (upstream, luminance>=128 binarized)"
    echo "pixel-match: $PCT% (min $MIN%)"
    date -u +"%Y-%m-%dT%H:%M:%SZ"
} > "$EV/evidence.txt"

if awk -v p="$PCT" -v m="$MIN" 'BEGIN {exit !(p < m)}'; then
    echo "FAIL: pixel-match $PCT% < evidence.min $MIN%" >&2
    exit 1
fi
echo "OK: pixel-match $PCT% >= evidence.min $MIN%"