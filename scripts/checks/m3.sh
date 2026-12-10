#!/bin/sh
# M3 ground-truth check: headless 10 frames of roms/2-ibm-logo.ch8 vs the
# committed UPSTREAM reference tests/refs/ibm-logo.png (Timendus suite picture,
# GPL-3.0 — never re-recorded from our own output, LESSONS.md). The reference is a
# crisp 12x scale of the 64x32 screen, so it MUST be reduced with -filter point
# (A10a): the default interpolating filter smears bright pixels and invents 119
# phantom lit px (349 instead of the true 230).
# Asserts the exact match measured 2026-12-10: overlap==230, extra==0, missed==0.
# Optional $1 overrides the reference path — used to prove the check can fail.
# Writes .git/openloop-evidence/{m3.ppm,m3.ref.ppm,m3.ref.txt,m3.on,m3.txt} (overwrite).
set -eu
cd "$(dirname "$0")/../.."

EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
ROM=roms/2-ibm-logo.ch8
FRAMES=10
REF="${1:-tests/refs/ibm-logo.png}"
WANT_OVERLAP=230

command -v convert >/dev/null 2>&1 || { echo "FAIL: ImageMagick convert needed for the reference compare" >&2; exit 1; }
[ -f "$ROM" ] || { echo "FAIL: ROM $ROM missing" >&2; exit 1; }
[ -f "$REF" ] || { echo "FAIL: reference $REF missing" >&2; exit 1; }

cargo run -q -p chip8-cli -- --frames "$FRAMES" --screenshot "$EV/m3.ppm" "$ROM" || exit 1
head -c 2 "$EV/m3.ppm" | grep -q P3 || { echo "FAIL: $EV/m3.ppm is not a P3 PPM" >&2; exit 1; }

# Reference -> 64x32 grayscale PPM (m3.ref.ppm, the named evidence file), then
# its luminance text, one value per pixel (2048 lines) for the compare.
convert "$REF" -filter point -resize 64x32! -colorspace Gray -depth 8 "$EV/m3.ref.ppm"
convert "$EV/m3.ref.ppm" -colorspace Gray -depth 8 txt:- \
    | sed -nE 's/.*gray[ab]?\(([0-9]+).*/\1/p' > "$EV/m3.ref.txt"
[ "$(wc -l < "$EV/m3.ref.txt")" -eq 2048 ] || { echo "FAIL: reference did not reduce to 2048 pixels" >&2; exit 1; }

# Our P3 PPM: skip the 3 header lines, each pixel is 3 identical samples.
awk 'NR>3 {for (i = 1; i <= NF; i += 3) print ($i >= 128) ? 1 : 0}' "$EV/m3.ppm" > "$EV/m3.on"

# overlap / extra / missed counts, binarized luminance >= 128.
read -r OVERLAP EXTRA MISSED <<EOF
$(paste "$EV/m3.on" "$EV/m3.ref.txt" | awk '
    { f = $1; r = ($2 >= 128) ? 1 : 0
      if (f == 1 && r == 1) o++
      else if (f == 1) e++
      else if (r == 1) m++ }
    END { printf "%d %d %d", o + 0, e + 0, m + 0 }')
EOF
OURS=$((OVERLAP + EXTRA))
REFS=$((OVERLAP + MISSED))

{
    echo "m3: headless --frames $FRAMES $ROM vs $REF (upstream, point-sampled, luminance>=128 binarized)"
    echo "lit: ours $OURS ref $REFS | overlap $OVERLAP extra $EXTRA missed $MISSED"
    echo "assert: overlap == $WANT_OVERLAP, extra == 0, missed == 0"
    date -u +"%Y-%m-%dT%H:%M:%SZ"
} > "$EV/m3.txt"

if [ "$OVERLAP" -ne "$WANT_OVERLAP" ] || [ "$EXTRA" -ne 0 ] || [ "$MISSED" -ne 0 ]; then
    echo "FAIL: overlap $OVERLAP (want $WANT_OVERLAP), extra $EXTRA (want 0), missed $MISSED (want 0)" >&2
    exit 1
fi
echo "OK: m3 exact match — overlap $OVERLAP, extra $EXTRA, missed $MISSED (ours $OURS / ref $REFS)"