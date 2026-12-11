#!/bin/sh
# M3 — opcode tests pass (ACCEPTANCE.md M3).
# 3-corax+ and 4-flags render their documented pass screens (reference pictures
# under scripts/checks/refs/, see REFERENCES.md; luminance-binarised compare
# with a per-reference mismatch ratchet), 6-keypad lights key 4 at its
# documented cursor block under scripted input, and 7-beep's beep flag must be
# observable in headless output (the CLI reports Cpu::beep()). Quirks defaults
# must be documented.
set -eu
cd "$(dirname "$0")/../.."

BIN=./target/debug/chip8-cli
EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
[ -x "$BIN" ] || { echo "m3: $BIN missing — run cargo build --workspace" >&2; exit 1; }
command -v python3 >/dev/null 2>&1 || { echo "m3: python3 needed to compare pixels" >&2; exit 1; }

# 1. corax+ and flags pass screens vs the suite's reference pictures.
for pair in "3-corax+:corax+" "4-flags:flags"; do
    rom="${pair%%:*}"; ref="${pair##*:}"
    out="$EV/m3-$ref.ppm"
    # 300 frames: 4-flags is still drawing its pass screen at 100 (measured:
    # 26 mismatch px at 100, 0 at 200+); 3-corax+ is stable from 60 on.
    "$BIN" --frames 300 --screenshot "$out" "roms/$rom.ch8" >/dev/null
    SIZE=$(stat -c %s "$out")
    [ "$SIZE" -eq 6157 ] || { echo "m3: $out is $SIZE bytes; exact P6 64x32 needs 6157" >&2; exit 1; }
    refpath="scripts/checks/refs/$ref.png"
    if [ ! -f "$refpath" ]; then
        echo "m3: reference $refpath missing — download from REFERENCES.md" >&2
        exit 1
    fi
    DIFF=$(python3 - "$out" "$refpath" <<'EOF'
import sys
from PIL import Image
# Same comparison as m2.sh: the references are amber-toned 768x384 pictures
# (12x our 64x32), so compare binarised luminance (off/on) with a NEAREST
# downscale. RGB-exact matching fails on colour and edge blur (measured:
# corax+ 2048 px, flags 2048 px with the old RGB-exact compare).
ours = Image.open(sys.argv[1]).convert("L")
ref = Image.open(sys.argv[2]).convert("L")
if ours.size != ref.size:
    ref = ref.resize(ours.size, Image.NEAREST)
print(sum(1 for a, b in zip(ours.getdata(), ref.getdata())
          if (a > 127) != (b > 127)))
EOF
)
    # Ratchet ceiling per reference (measured 2026-12-11, never re-recorded
    # from our own output): flags is pixel-exact (0); corax+ keeps a stable
    # 2-px residual at (47,23)/(49,24) across all 64 quirk combinations and
    # 60..5000 frames — documented in NOTES.md, not a golden.
    case "$ref" in
        corax+) LIMIT=${M3_MAXDIFF:-2} ;;
        *)      LIMIT=${M3_MAXDIFF:-0} ;;
    esac
    if [ "$DIFF" -gt "$LIMIT" ]; then
        echo "m3: $rom mismatch $DIFF px vs $refpath > M3_MAXDIFF $LIMIT" >&2
        exit 1
    fi
    echo "m3: $rom pass screen matches $refpath ($DIFF px <= $LIMIT)"
done

# 2. 6-keypad: a scripted press must light a key (ACCEPTANCE M3).
# The ROM opens with a menu; key 1 selects the Ex9E test (the suite README:
# "press any of the numbers 1 to 3 ... to jump to the corresponding test"),
# and the press must be held long enough for the menu's blink loop to poll
# it (measured: release before frame 50 is missed, frame 50+ works). The
# Ex9E test then lights the pressed key with its 7x6 cursor sprite at the
# ROM's own documented coordinate for key 4 (`16 9 # 4` in the suite source,
# cursor = 6 rows of 0b11111110) — exact pixels, not "something moved".
SELECT="$EV/m3-keypad-select.txt"
PRESS="$EV/m3-keypad-press.txt"
printf '10 1 press\n50 1 release\n' >"$SELECT"
printf '10 1 press\n50 1 release\n100 4 press\n' >"$PRESS"
FRAMES=300
"$BIN" --frames "$FRAMES" --input "$SELECT" --screenshot "$EV/m3-keypad-select.ppm" roms/6-keypad.ch8 >/dev/null
"$BIN" --frames "$FRAMES" --input "$PRESS" --screenshot "$EV/m3-keypad-pressed.ppm" roms/6-keypad.ch8 >/dev/null
if cmp -s "$EV/m3-keypad-select.ppm" "$EV/m3-keypad-pressed.ppm"; then
    echo "m3: 6-keypad frame unchanged under scripted press — input not reaching core?" >&2
    exit 1
fi
if ! python3 - "$EV/m3-keypad-select.ppm" "$EV/m3-keypad-pressed.ppm" <<'EOF'
import sys
from PIL import Image

a = Image.open(sys.argv[1]).convert("L")  # Ex9E test selected, no key held
b = Image.open(sys.argv[2]).convert("L")  # key 4 held down
on = lambda im, x, y: im.getpixel((x, y)) > 127
# Key 4's cursor block: the ROM's own data (`16 9 # 4` + a 6-row cursor
# sprite of 0b11111110 -> 7 columns x 6 rows at (16,9)).
block = [(x, y) for y in range(9, 15) for x in range(16, 23)]
diff = {(x, y) for y in range(32) for x in range(64)
        if on(a, x, y) != on(b, x, y)}
outside = sorted(diff - set(block))
if outside:
    sys.exit(f"m3: 6-keypad key-4 press changed pixels outside the documented "
             f"cursor block: {outside[:8]}")
toggled = len(diff & set(block))
if toggled != len(block):
    sys.exit(f"m3: 6-keypad key 4 toggled {toggled}/{len(block)} pixels of its "
             f"documented cursor block (16,9)-(22,14), expected all")
# The cursor is drawn with XOR over the key label, so "lit" means strictly
# more pixels on in the block than before the press.
before = sum(1 for x, y in block if on(a, x, y))
after = sum(1 for x, y in block if on(b, x, y))
if after <= before:
    sys.exit(f"m3: 6-keypad key-4 block not lit by the press "
             f"({before} px on before, {after} px after)")
EOF
then
    exit 1
fi
echo "m3: 6-keypad lights key 4 at its documented cursor block (16,9)-(22,14)"

# 3. 7-beep: the beep flag must be observable in headless output, and the
# report must show a nonzero frame count (a run that prints nothing proves the
# ROM never set the sound timer — see chip8-cli/tests/beep_report.rs).
if ! "$BIN" --frames 60 --screenshot "$EV/m3-beep.ppm" roms/7-beep.ch8 2>&1 \
        | grep -Eq 'beep: sound timer set in [1-9][0-9]* of'; then
    echo "m3: headless output does not report a nonzero beep flag — CLI must expose Cpu::beep()" >&2
    exit 1
fi
echo "m3: 7-beep exposes the beep flag"

# 4. Quirks defaults chosen and documented (comment in quirks.rs).
grep -qi 'default' chip8-core/src/quirks.rs || {
    echo "m3: quirks defaults not documented in chip8-core/src/quirks.rs" >&2
    exit 1
}
echo "m3: quirks defaults documented"
echo "m3: PASS"