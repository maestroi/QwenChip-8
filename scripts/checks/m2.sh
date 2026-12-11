#!/bin/sh
# M2 — logo test ROMs render (ACCEPTANCE.md M2).
# Renders roms/1-chip8-logo.ch8 and roms/2-ibm-logo.ch8 headless (30 frames),
# requires non-blank frames, then pixel-compares each against the upstream
# suite's documented reference picture (scripts/checks/refs/, see
# REFERENCES.md). Mismatch ratchet: M2_MAXDIFF pixels per image (default 0).
# Fails while the reference pictures are not stored locally.
set -eu
cd "$(dirname "$0")/../.."

BIN=./target/debug/chip8-cli
EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
[ -x "$BIN" ] || { echo "m2: $BIN missing — run cargo build --workspace" >&2; exit 1; }

command -v python3 >/dev/null 2>&1 || { echo "m2: python3 needed to parse PPM/PNG" >&2; exit 1; }

for pair in "1-chip8-logo:chip-8-logo" "2-ibm-logo:ibm-logo"; do
    rom="${pair%%:*}"; ref="${pair##*:}"
    out="$EV/m2-$ref.ppm"
    "$BIN" --frames 30 --screenshot "$out" "roms/$rom.ch8" >/dev/null
    SIZE=$(stat -c %s "$out")
    [ "$SIZE" -eq 6157 ] || { echo "m2: $out is $SIZE bytes; exact P6 64x32 needs 6157" >&2; exit 1; }
    NONZERO=$(tr -d '\000' <"$out" | wc -c)
    [ "$NONZERO" -gt 100 ] || { echo "m2: $rom frame blank ($NONZERO non-zero bytes)" >&2; exit 1; }
    refpath="scripts/checks/refs/$ref.png"
    if [ ! -f "$refpath" ]; then
        echo "m2: reference $refpath missing — download from REFERENCES.md (never record a golden from our own output)" >&2
        exit 1
    fi
    MAXDIFF=$(python3 - "$out" "$refpath" <<'EOF'
import sys
from PIL import Image
# The reference PNGs are amber-toned (dark amber = off, bright amber = on,
# 768x384 = 12x of our 64x32). Compare binarised luminance (off/on) with a
# NEAREST downscale so exact 12x block alignment is preserved; RGB-exact
# matching fails on colour and bicubic edge blur (measured: 2048/19 px).
ours = Image.open(sys.argv[1]).convert("L")
ref = Image.open(sys.argv[2]).convert("L")
if ours.size != ref.size:
    ref = ref.resize(ours.size, Image.NEAREST)
diff = sum(1 for a, b in zip(ours.getdata(), ref.getdata())
           if (a > 127) != (b > 127))
print(diff)
EOF
)
    LIMIT=${M2_MAXDIFF:-0}
    if [ "$MAXDIFF" -gt "$LIMIT" ]; then
        echo "m2: $rom frame mismatch $MAXDIFF px vs $refpath > M2_MAXDIFF $LIMIT" >&2
        exit 1
    fi
    echo "m2: $rom frame matches $refpath ($MAXDIFF mismatch px <= $LIMIT)"
done
echo "m2: PASS"