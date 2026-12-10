#!/bin/sh
# m2.sh — ACCEPTANCE M2 check: the IBM logo renders.
#
# M2 is met iff, all of:
#   - chip8-cli runs roms/2-ibm-logo.ch8 headless (--frames 60) and exits 0
#   - the screenshot is a P6 PPM with the documented 64x32/255 text header
#     (13 bytes) and exactly 6144 payload bytes
#   - the frame is non-blank (at least one non-zero pixel byte)
#   - the frame matches the recorded reference
#     $(git rev-parse --git-dir)/openloop-evidence/m2-frame.ref.ppm byte-for-byte
#
# Exit 0 = M2 met; exit 1 = any condition fails. Honest FAIL until Phase 3 M2:
# the emulator cannot draw sprites yet, so the frame is blank and no reference
# exists (LESSONS.md: record a reference only against something outside our own
# output, e.g. the Timendus documented IBM-logo screen). POSIX sh (dash).
cd "$(dirname "$0")/../.." || exit 1

bin=target/debug/chip8-cli
rom=roms/2-ibm-logo.ch8
gitdir=$(git rev-parse --git-dir 2>/dev/null) || {
    echo "m2.sh: FAIL: not inside a git repo" >&2
    exit 1
}
ev="$gitdir/openloop-evidence"
frame="$ev/m2-frame.ppm"
ref="$ev/m2-frame.ref.ppm"
report="$ev/m2-frame.txt"

[ -x "$bin" ] || { echo "m2.sh: FAIL: $bin missing — run scripts/checks/m1.sh first" >&2; exit 1; }
[ -f "$rom" ] || { echo "m2.sh: FAIL: $rom missing (see roms/LICENSES.md)" >&2; exit 1; }
mkdir -p "$ev" || { echo "m2.sh: FAIL: cannot create $ev" >&2; exit 1; }

if ! "$bin" --frames 60 --screenshot "$frame" "$rom" > "$ev/m2-run.log" 2>&1; then
    echo "m2.sh: FAIL: chip8-cli exited non-zero on $rom (see $ev/m2-run.log)" >&2
    exit 1
fi

# Header: documented Netpbm P6 text header, lines 1-3 ("P6", "64 32", "255").
[ "$(head -1 "$frame")" = "P6" ] || { echo "m2.sh: FAIL: $frame is not a P6 PPM" >&2; exit 1; }
[ "$(sed -n 2p "$frame")" = "64 32" ] || { echo "m2.sh: FAIL: $frame is not 64x32" >&2; exit 1; }
[ "$(sed -n 3p "$frame")" = "255" ] || { echo "m2.sh: FAIL: $frame maxval is not 255" >&2; exit 1; }

# Payload: bytes 14.. (13-byte header) must be exactly 64*32*3 = 6144 bytes.
payload=$(tail -c +14 "$frame" | wc -c)
[ "$payload" -eq 6144 ] || { echo "m2.sh: FAIL: payload is $payload bytes, expected 6144" >&2; exit 1; }

nonzero=$(tail -c +14 "$frame" | tr -d '\000' | wc -c)
if [ "$nonzero" -eq 0 ]; then
    echo "m2.sh: FAIL: frame is blank (0 non-zero pixel bytes) — the IBM logo did not render" >&2
    printf 'm2-frame: FAIL blank (0 non-zero pixel bytes)\n' > "$report"
    exit 1
fi

if [ ! -f "$ref" ]; then
    echo "m2.sh: FAIL: no recorded reference $ref — record it only after judging the frame against the Timendus documented IBM-logo screen" >&2
    printf 'm2-frame: FAIL no-reference (non-blank, %s non-zero bytes)\n' "$nonzero" > "$report"
    exit 1
fi

if cmp -s "$frame" "$ref"; then
    printf 'm2-frame: PASS 64x32, non-blank (%s non-zero bytes), byte-matches %s\n' "$nonzero" "$ref" > "$report"
    echo "m2.sh: PASS — IBM logo frame is 64x32, non-blank, matches recorded reference"
    exit 0
fi

mismatch=$(cmp "$frame" "$ref" 2>&1)
echo "m2.sh: FAIL: frame does not match reference ($mismatch)" >&2
printf 'm2-frame: FAIL mismatch vs reference (%s)\n' "$mismatch" > "$report"
exit 1
