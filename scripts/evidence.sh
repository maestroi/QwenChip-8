#!/usr/bin/env bash
# scripts/evidence.sh — M9 evidence ratchet (GOAL evidence rule).
# Runs the logo ROM headless, saves frame.ppm + evidence.txt under
# $(git rev-parse --git-dir)/openloop-evidence/, and exits 1 when the
# non-blank pixel-byte count is worse than the ratchet in evidence.min.
# Ratchet rule: raise evidence.min when the count improves; never lower it.
set -eu
cd "$(dirname "$0")/.."

ROM=roms/1-chip8-logo.ch8
FRAMES=60
BIN=target/debug/chip8-cli
OUT="$(git rev-parse --git-dir)/openloop-evidence"
MIN=evidence.min

[ -f "$ROM" ] || { echo "evidence: FAIL $ROM missing (roms/ is git-ignored)" >&2; exit 1; }
[ -x "$BIN" ] || cargo build --workspace >/dev/null 2>&1

mkdir -p "$OUT"
"$BIN" --frames "$FRAMES" --screenshot "$OUT/frame.ppm" "$ROM" >/dev/null 2>&1 \
  || { echo "evidence: FAIL headless run exited nonzero" >&2; exit 1; }

# Nonzero bytes after the 13-byte P6 header — same count as check-milestones nonblank.
# shortcut: grep -c exits 1 on a zero count; `|| true` keeps set -e alive, count is still printed.
n=$(tail -c +14 "$OUT/frame.ppm" | od -An -v -tu1 | tr -s ' ' '\n' | sed '/^$/d' | grep -cv '^0$' || true)

min=0
[ -f "$MIN" ] && min=$(cat "$MIN")

{
  echo "rom: $ROM"
  echo "frames: $FRAMES"
  echo "nonblank-pixel-bytes: $n"
  echo "evidence.min: $min"
  echo "date: $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} > "$OUT/evidence.txt"

if [ "$n" -lt "$min" ]; then
  echo "evidence: FAIL nonblank=$n < evidence.min=$min (regression)" >&2
  exit 1
fi
echo "evidence: OK nonblank=$n >= evidence.min=$min"