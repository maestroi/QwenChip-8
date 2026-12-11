#!/bin/sh
# M7 — Danm8ku headless proof (ACCEPTANCE.md M7, proxy for the human check).
# SHARPENED 2026-12-11 (DIRECTION M7 focus): the old check only proved
# "input changes the frame" (any difference between matched 600-frame runs) —
# it never showed play actually starting. This proves PLAY STARTS: the title
# band matches the chip8Archive reference, then after a scripted start + held
# movement key the craft sprite appears, the title is cleared, the craft
# MOVES, and bullets fire (GOAL.md success item 3).
set -eu
cd "$(dirname "$0")/../.."

BIN=./target/debug/chip8-cli
EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
[ -x "$BIN" ] || { echo "m7: $BIN missing — run cargo build --workspace" >&2; exit 1; }

# Title frame (no input, 60 frames = the full title): non-blank.
"$BIN" --frames 60 --screenshot "$EV/m7-title.ppm" roms/danm8ku.ch8 >/dev/null
SIZE=$(stat -c %s "$EV/m7-title.ppm")
[ "$SIZE" -eq 6157 ] || { echo "m7: title frame is $SIZE bytes; need 6157" >&2; exit 1; }
NONZERO=$(tr -d '\000' <"$EV/m7-title.ppm" | wc -c)
[ "$NONZERO" -gt 100 ] || { echo "m7: title frame blank ($NONZERO non-zero bytes)" >&2; exit 1; }

# Scripted input: start the game (danm8ku's ExA1 start chain reads keys 5/7/8/9;
# key 1 is inert) then HOLD movement key 9 to drive the craft. M7_KEYS_FILE
# overrides the script so tests/test_m7_input.py and tests/test_m7_play.py can
# prove the check fails on inert input or a craft that cannot move.
if [ -n "${M7_KEYS_FILE:-}" ]; then
    KEYS="$M7_KEYS_FILE"
    [ -f "$KEYS" ] || { echo "m7: M7_KEYS_FILE $KEYS not found" >&2; exit 1; }
else
    KEYS="$EV/m7-keys.txt"
    printf '100 5 press\n110 5 release\n150 9 press\n900 9 release\n' >"$KEYS"
fi
# Deterministic runs (fixed RNG seed): craft under the script at 200/900 frames,
# bullets at 1200. The title frame was rendered above (no input).
"$BIN" --frames 200  --input "$KEYS" --screenshot "$EV/m7-craft200.ppm" roms/danm8ku.ch8 >/dev/null
"$BIN" --frames 900  --input "$KEYS" --screenshot "$EV/m7-craft900.ppm" roms/danm8ku.ch8 >/dev/null
"$BIN" --frames 1200 --input "$KEYS" --screenshot "$EV/m7-fire1200.ppm" roms/danm8ku.ch8 >/dev/null

python3 - "$EV/m7-title.ppm" "$EV/m7-craft200.ppm" "$EV/m7-craft900.ppm" "$EV/m7-fire1200.ppm" <<'EOF'
import sys
# Reference title band rows 0x0B..0x14, extracted from chip8Archive title.gif
# frame 0 (same masks as chip8-core/tests/danm8ku_title.rs — reference data,
# NOT recorded from this emulator's output).
REF = [0x00019E000630307C, 0x30D9BF04C638307C, 0x30DFB30EE73878C4,
       0x30CFBF1FF378F884, 0x30C3BF1BB378D984, 0x38C7B3BBBB79FD84,
       0x19CFB1B39BF9FCC4, 0x1F9FB9B39BDB8EFC, 0x0F199FB39B9B063C,
       0x00001F0000000000]
def load(p):
    d = open(p, "rb").read()
    head, wh, maxv, pix = d.split(b"\n", 3)
    w, h = (int(t) for t in wh.split())
    return [[bool(pix[(y*w+x)*3]) for x in range(w)] for y in range(h)]
def band_masks(g):
    return [sum(1 << x for x in range(len(g[11+i])) if g[11+i][x]) for i in range(10)]
def band_px(g):
    return sum(1 for i in range(10) for x in range(len(g[0])) if g[11+i][x])
def craft(g):
    h, w = len(g), len(g[0])
    for y in range(h-2):
        for x in range(w-2):
            if (g[y][x] and g[y][x+1] and not g[y][x+2] and not g[y+1][x]
                    and g[y+1][x+1] and g[y+1][x+2] and g[y+2][x] and g[y+2][x+1]):
                return (x, y)
    return None
def fail(m):
    sys.stderr.write("m7: " + m + "\n"); sys.exit(1)
title, c2, c9, fire = (load(p) for p in sys.argv[1:5])
mism = sum(bin(a ^ b).count("1") for a, b in zip(band_masks(title), REF))
if mism > 8:
    fail("title band deviates from the reference title.gif: %d mismatched px" % mism)
g9 = craft(c9)
if g9 is None:
    fail("no craft sprite after the scripted start — play did not start")
tb, cb = band_px(title), band_px(c9)
if cb >= tb:
    fail("title band not cleared by play (%d -> %d px)" % (tb, cb))
g2 = craft(c2)
if g2 is None:
    fail("no craft sprite at the early sample frame")
if g2 == g9:
    fail("craft did not move under the held key at %s — play is not interactive" % (g2,))
fp = sum(1 for y in range(len(fire)) for x in range(57) if fire[y][x])
if fp <= 6:
    fail("no bullets fired (play area %d px <= craft 6 px)" % fp)
print("m7: title band matches the reference title.gif (%d mismatched px)" % mism)
print("m7: play starts — craft at %s, title band cleared (%d -> %d px)" % (g9, tb, cb))
print("m7: craft moved under held key (x %d -> %d) — play actually starts" % (g2[0], g9[0]))
print("m7: bullets fired (%d play-area px > craft 6 px)" % fp)
EOF

echo "m7: PASS"