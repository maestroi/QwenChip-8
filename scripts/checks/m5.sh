#!/bin/sh
# M5 ground-truth check: the br8kout paddle responds to scripted input in the
# CORRECT direction. Three headless 140-frame runs of roms/br8kout.ch8:
#   base — no keys                  -> paddle row 30 lit x = 30-35 (measured;
#                                      QA independently reproduced 2026-12-10)
#   a    — key-7 lines of the keys file ('a' in the TUI) -> 22-27 (LEFT)
#   d    — key-9 lines of the keys file ('d' in the TUI) -> 42-47 (RIGHT)
# Asserts the exact measured ranges and the GOAL alive-check (each keyed frame
# differs from the baseline frame). Direction 7=LEFT / 9=RIGHT is cross-verified
# (B3a handoff + QA reproduction); the ranges are measured, deterministic ROM
# behaviour — not a golden of suspect output.
# Optional $1 overrides the keys file — used to prove the check can fail.
# Writes .git/openloop-evidence/{m5.base.ppm,m5.a.ppm,m5.d.ppm,m5.txt} (overwrite).
set -eu
cd "$(dirname "$0")/../.."

EV="$(git rev-parse --git-dir)/openloop-evidence"
mkdir -p "$EV"
ROM=roms/br8kout.ch8
KEYS="${1:-tests/keys/br8kout.txt}"
FRAMES=140

[ -f "$ROM" ] || { echo "FAIL: ROM $ROM missing" >&2; exit 1; }
[ -f "$KEYS" ] || { echo "FAIL: keys file $KEYS missing" >&2; exit 1; }

# Per-key variants of the committed script (hex 7 = 'a' LEFT, 9 = 'd' RIGHT).
awk '$2 == "7"' "$KEYS" > "$EV/m5.a.keys"
awk '$2 == "9"' "$KEYS" > "$EV/m5.d.keys"

cargo run -q -p chip8-cli -- --frames "$FRAMES" --screenshot "$EV/m5.base.ppm" "$ROM"
cargo run -q -p chip8-cli -- --frames "$FRAMES" --input "$EV/m5.a.keys" --screenshot "$EV/m5.a.ppm" "$ROM"
cargo run -q -p chip8-cli -- --frames "$FRAMES" --input "$EV/m5.d.keys" --screenshot "$EV/m5.d.ppm" "$ROM"

# Row-30 lit x values, sorted (PPM P3: 3 header lines, 3 samples per pixel).
row30() {
    awk 'NR>3 {for (i = 1; i <= NF; i += 3) {px++; x = (px-1) % 64; y = int((px-1)/64); if ($i >= 128 && y == 30) print x}}' "$1" | sort -n | uniq | xargs
}
BASE="$(row30 "$EV/m5.base.ppm")"
A="$(row30 "$EV/m5.a.ppm")"
D="$(row30 "$EV/m5.d.ppm")"

REPORT="$EV/m5.txt"
{
    echo "m5: br8kout paddle vs scripted input (keys: $KEYS, $FRAMES frames)"
    echo "base row30: [$BASE]"
    echo "a(7) row30: [$A]  -> must be LEFT of base"
    echo "d(9) row30: [$D]  -> must be RIGHT of base"
    date -u +"%Y-%m-%dT%H:%M:%SZ"
} > "$REPORT"

fail=0
note() { echo "FAIL: $*" >&2; fail=1; }

# Alive-check (GOAL.md): a keyed frame must differ from the baseline frame.
cmp -s "$EV/m5.base.ppm" "$EV/m5.a.ppm" && note "the 'a' run frame equals the baseline frame (no input effect)"
cmp -s "$EV/m5.base.ppm" "$EV/m5.d.ppm" && note "the 'd' run frame equals the baseline frame (no input effect)"

# Exact measured paddle ranges (row 30), and the direction they encode.
[ "$BASE" = "30 31 32 33 34 35" ] || note "baseline paddle [$BASE] != measured [30 31 32 33 34 35]"
[ "$A" = "22 23 24 25 26 27" ] || note "'a'(7) paddle [$A] != measured LEFT [22 23 24 25 26 27]"
[ "$D" = "42 43 44 45 46 47" ] || note "'d'(9) paddle [$D] != measured RIGHT [42 43 44 45 46 47]"

# Direction sanity on top of the exact ranges: 'a' strictly left, 'd' strictly right.
base_min=${BASE%% *}; base_max=${BASE##* }
[ -n "$A" ] && [ "$(echo "$A" | awk '{print $NF}')" -lt "$base_min" ] || note "'a' run is not strictly LEFT of the baseline"
[ -n "$D" ] && [ "$(echo "$D" | awk '{print $1}')" -gt "$base_max" ] || note "'d' run is not strictly RIGHT of the baseline"

if [ "$fail" -ne 0 ]; then
    echo "FAIL: m5 br8kout paddle check failed (see $REPORT)" >&2
    exit 1
fi
echo "OK: m5 br8kout paddle responds to scripted input — 'a'(7) LEFT to x $A, 'd'(9) RIGHT to x $D vs baseline [$BASE]; alive-check passed"
echo "Human confirmation (M5 UX): run 'cargo run -p chip8-cli -- --tui roms/br8kout.ch8',"
echo "press 'a'/'d' — the paddle must slide left/right, Esc restores the terminal; paste the report into NOTES.md."
