#!/bin/sh
# M3 — opcode tests pass (ACCEPTANCE.md M3).
# 3-corax+ and 4-flags render their documented pass screens (reference pictures
# under scripts/checks/refs/, see REFERENCES.md; ratchet M3_MAXDIFF px),
# 6-keypad lights a key under scripted input (frame must differ from the
# no-input frame), and 7-beep's beep flag must be observable in headless
# output (CLI must expose Cpu::beep()). Quirks defaults must be documented.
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
    "$BIN" --frames 100 --screenshot "$out" "roms/$rom.ch8" >/dev/null
    refpath="scripts/checks/refs/$ref.png"
    if [ ! -f "$refpath" ]; then
        echo "m3: reference $refpath missing — download from REFERENCES.md" >&2
        exit 1
    fi
    DIFF=$(python3 - "$out" "$refpath" <<'EOF'
import sys
from PIL import Image
ours = Image.open(sys.argv[1]).convert("RGB")
ref = Image.open(sys.argv[2]).convert("RGB")
if ours.size != ref.size:
    ref = ref.resize(ours.size)
print(sum(1 for a, b in zip(ours.getdata(), ref.getdata()) if a != b))
EOF
)
    LIMIT=${M3_MAXDIFF:-0}
    if [ "$DIFF" -gt "$LIMIT" ]; then
        echo "m3: $rom mismatch $DIFF px vs $refpath > M3_MAXDIFF $LIMIT" >&2
        exit 1
    fi
    echo "m3: $rom pass screen matches $refpath ($DIFF px <= $LIMIT)"
done

# 2. 6-keypad: a scripted press must change the frame (key lights up).
KEYS="$EV/m3-keypad-keys.txt"
printf '30 4 press\n' >"$KEYS"
"$BIN" --frames 60 --screenshot "$EV/m3-keypad-plain.ppm" roms/6-keypad.ch8 >/dev/null
"$BIN" --frames 60 --input "$KEYS" --screenshot "$EV/m3-keypad-pressed.ppm" roms/6-keypad.ch8 >/dev/null
if cmp -s "$EV/m3-keypad-plain.ppm" "$EV/m3-keypad-pressed.ppm"; then
    echo "m3: 6-keypad frame unchanged under scripted press — input not reaching core?" >&2
    exit 1
fi
echo "m3: 6-keypad lights a key under scripted input"

# 3. 7-beep: the beep flag must be observable in headless output.
if ! "$BIN" --frames 60 --screenshot "$EV/m3-beep.ppm" roms/7-beep.ch8 2>&1 | grep -qi beep; then
    echo "m3: headless output does not mention the beep flag — CLI must expose Cpu::beep()" >&2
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