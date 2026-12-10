#!/bin/sh
# M2 check (strengthened, 2026-12-10): headless 10 frames of roms/1-chip8-logo.ch8
# must exit 0 with a P3 PPM AND pixel-match the committed UPSTREAM reference
# tests/refs/chip-8-logo.png (Timendus suite picture, GPL-3.0 — never re-recorded
# from our own output). The old criterion (exit 0 + P3 + a bare 520 lit-px count)
# was WEAK per GOAL.md; this asserts the exact match measured 2026-12-10
# (compare -metric AE = 0 on the same frame): overlap==520, extra==0, missed==0.
# The reference is a crisp 12x scale, so it MUST be reduced with -filter point
# (A10a lesson: interpolating reduce inflates the ref count).
# Optional $1 overrides the reference path — used to prove the check can fail.
# Writes .git/openloop-evidence/{m2.ppm,m2.ref.ppm,m2.ref.txt,m2.on,m2.txt} (overwrite).
set -eu
cd "$(dirname "$0")/../.."

EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
ROM=roms/1-chip8-logo.ch8
FRAMES=10
REF="${1:-tests/refs/chip-8-logo.png}"
WANT_OVERLAP=520

command -v convert >/dev/null 2>&1 || { echo "FAIL: ImageMagick convert needed for the reference compare" >&2; exit 1; }
[ -f "$ROM" ] || { echo "FAIL: ROM $ROM missing" >&2; exit 1; }
[ -f "$REF" ] || { echo "FAIL: reference $REF missing" >&2; exit 1; }

cargo run -q -p chip8-cli -- --frames "$FRAMES" --screenshot "$EV/m2.ppm" "$ROM" || exit 1
head -c 2 "$EV/m2.ppm" | grep -q P3 || { echo "FAIL: $EV/m2.ppm is not a P3 PPM" >&2; exit 1; }

# Reference -> 64x32 grayscale PPM (m2.ref.ppm, the named evidence file), then
# its luminance text, one value per pixel (2048 lines) for the compare.
convert "$REF" -filter point -resize 64x32! -colorspace Gray -depth 8 "$EV/m2.ref.ppm"
convert "$EV/m2.ref.ppm" -colorspace Gray -depth 8 txt:- \
    | sed -nE 's/.*gray[ab]?\(([0-9]+).*/\1/p' > "$EV/m2.ref.txt"
[ "$(wc -l < "$EV/m2.ref.txt")" -eq 2048 ] || { echo "FAIL: reference did not reduce to 2048 pixels" >&2; exit 1; }

# Our P3 PPM: skip the 3 header lines, each pixel is 3 identical samples.
awk 'NR>3 {for (i = 1; i <= NF; i += 3) print ($i >= 128) ? 1 : 0}' "$EV/m2.ppm" > "$EV/m2.on"

# overlap / extra / missed counts, binarized luminance >= 128.
read -r OVERLAP EXTRA MISSED <<EOF
$(paste "$EV/m2.on" "$EV/m2.ref.txt" | awk '
    { f = $1; r = ($2 >= 128) ? 1 : 0
      if (f == 1 && r == 1) o++
      else if (f == 1) e++
      else if (r == 1) m++ }
    END { printf "%d %d %d", o + 0, e + 0, m + 0 }')
EOF
OURS=$((OVERLAP + EXTRA))
REFS=$((OVERLAP + MISSED))

{
    echo "m2: headless --frames $FRAMES $ROM vs $REF (upstream, point-sampled, luminance>=128 binarized)"
    echo "lit: ours $OURS ref $REFS | overlap $OVERLAP extra $EXTRA missed $MISSED"
    echo "assert: overlap == $WANT_OVERLAP, extra == 0, missed == 0"
    date -u +"%Y-%m-%dT%H:%M:%SZ"
} > "$EV/m2.txt"

if [ "$OVERLAP" -ne "$WANT_OVERLAP" ] || [ "$EXTRA" -ne 0 ] || [ "$MISSED" -ne 0 ]; then
    echo "FAIL: overlap $OVERLAP (want $WANT_OVERLAP), extra $EXTRA (want 0), missed $MISSED (want 0)" >&2
    exit 1
fi
echo "OK: m2 chip8-logo exact match — overlap $OVERLAP, extra $EXTRA, missed $MISSED (ours $OURS / ref $REFS)"
