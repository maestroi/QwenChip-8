#!/bin/sh
# M5 — Br8kout headless proof (ACCEPTANCE.md M5).
# Title frame non-blank; with --input keys.txt the frame after scripted paddle
# input differs from the frame before it IN THE PADDLE REGION (bottom rows),
# not merely anywhere. keys.txt (hex paddle keys 7/9 script) is part of this
set -eu
cd "$(dirname "$0")/../.."

BIN=./target/debug/chip8-cli
EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
[ -x "$BIN" ] || { echo "m5: $BIN missing — run cargo build --workspace" >&2; exit 1; }
[ -f keys.txt ] || { echo "m5: keys.txt missing — create the paddle 7/9 script (PLAN M5)" >&2; exit 1; }

# Title frame non-blank.
"$BIN" --frames 10 --screenshot "$EV/m5-title.ppm" roms/br8kout.ch8 >/dev/null
SIZE=$(stat -c %s "$EV/m5-title.ppm")
[ "$SIZE" -eq 6157 ] || { echo "m5: title frame is $SIZE bytes; need 6157" >&2; exit 1; }
NONZERO=$(tr -d '\000' <"$EV/m5-title.ppm" | wc -c)
[ "$NONZERO" -gt 100 ] || { echo "m5: title frame blank ($NONZERO non-zero bytes)" >&2; exit 1; }

# Before/after the scripted paddle input, compared in the bottom rows only.
"$BIN" --frames 60 --screenshot "$EV/m5-before.ppm" roms/br8kout.ch8 >/dev/null
"$BIN" --frames 60 --input keys.txt --screenshot "$EV/m5-after.ppm" roms/br8kout.ch8 >/dev/null
DIFF=$(python3 - "$EV/m5-before.ppm" "$EV/m5-after.ppm" 6 <<'EOF'
import sys
def load(p):
    d = open(p, "rb").read()
    head, wh, maxv, pix = d.split(b"\n", 3)
    assert head == b"P6", head
    assert maxv == b"255", maxv
    w, h = (int(t) for t in wh.split())
    return w, h, pix
w1, h1, a = load(sys.argv[1])
w2, h2, b = load(sys.argv[2])
assert (w1, h1) == (w2, h2), (w1, h1, w2, h2)
rows = int(sys.argv[3])
start = (h1 - rows) * w1 * 3
print(sum(1 for x, y in zip(a[start:], b[start:]) if x != y))
EOF
)
if [ "$DIFF" -eq 0 ]; then
    echo "m5: bottom-6-rows identical with and without --input keys.txt — input may not reach the core" >&2
    exit 1
fi
echo "m5: paddle region differs under scripted input ($DIFF bytes changed in bottom 6 rows)"
echo "m5: PASS"