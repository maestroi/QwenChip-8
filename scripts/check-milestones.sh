#!/usr/bin/env bash
# scripts/check-milestones.sh — runs the real ACCEPTANCE.md commands for M1..M9.
# Prints PASS/FAIL(+reason) per milestone; golden compares SKIP until roms/ref/ exists.
# Exit 1 if any milestone fails. Usage: scripts/check-milestones.sh
set -u
cd "$(dirname "$0")/.."

BIN=target/debug/chip8-cli
FAILS=0
pass() { echo "PASS $1 $2"; }
fail() { echo "FAIL $1 $2"; FAILS=$((FAILS + 1)); }

# Non-blank 64x32 P6 PPM check: header P6, 6144 pixel bytes, >=1 nonzero.
# shortcut: assumes the exact 13-byte header "P6\n64 32\n255\n" our writer emits;
# upgrade to a real PPM parser only if the writer's header ever varies.
nonblank() {
  local f=$1 n
  [ -s "$f" ] || return 1
  [ "$(head -c 2 "$f")" = "P6" ] || return 1
  [ "$(tail -c +14 "$f" | wc -c)" -eq 6144 ] || return 1
  n=$(tail -c +14 "$f" | od -An -v -tu1 | tr -s ' ' '\n' | sed '/^$/d' | grep -cv '^0$')
  [ "$n" -gt 0 ]
}

# Golden compare: pixel-match % against roms/ref/<name>.ppm (3 RGB bytes per
# pixel after the 13-byte P6 header), ratcheted by goldens.min (raise, never lower).
# Sets GOLDEN_NOTE; rc 0 = pass or SKIP (no golden yet), rc 1 = below the ratchet.
GOLDEN_NOTE=""
golden() {
  local g="roms/ref/$1.ppm" match=0 gmin=100
  if [ ! -f "$g" ]; then GOLDEN_NOTE="golden SKIP ($g absent)"; return 0; fi
  match=$(paste <(tail -c +14 "$g" | od -An -v -tu1 -w3) \
                <(tail -c +14 "$2" | od -An -v -tu1 -w3) \
        | awk '{m += ($1==$4 && $2==$5 && $3==$6)} END {printf "%d", m*100/NR}')
  [ -f goldens.min ] && gmin=$(cat goldens.min)
  if [ "$match" -lt "$gmin" ]; then
    GOLDEN_NOTE="golden FAIL (match ${match}% < goldens.min=$gmin)"
    return 1
  fi
  GOLDEN_NOTE="golden PASS (match ${match}% >= goldens.min=$gmin)"
}

# 2.12a sampled-px diff of a 64x32 P6 PPM vs a reference PNG (the
# /tmp/opencode/quirksdiff.py pattern): 12x block-centre sampling, bright
# channel (R) > 200 threshold. Prints the differing-pixel count; nonzero rc
# = compute error (missing/bad PIL image or PPM). Used by m4's 5-quirks-result
# reference ratchet arm (2.12c-iii-d-5e-ii) instead of cmp-vs-own-golden.
quirks_ref_diff() { # <ours.ppm> <ref.png>
  python3 - "$1" "$2" <<'PY'
import sys
from PIL import Image
ours_path, ref_path = sys.argv[1], sys.argv[2]
ref = Image.open(ref_path).convert('RGB')
W, H = ref.size
assert (W, H) == (768, 384), (W, H)
sx, sy = W // 64, H // 32  # 12, 12
d = open(ours_path, 'rb').read()
assert d[:13] == b'P6\n64 32\n255\n', 'bad PPM header'
px = d[13:]
diff = 0
for y in range(32):
    for x in range(64):
        if (px[(y * 64 + x) * 3] > 200) != (ref.getpixel((x * sx + sx // 2, y * sy + sy // 2))[0] > 200):
            diff += 1
print(diff)
PY
}

# Run the CLI headless on a rom; rc = cli exit code.
run() { # <rom> <frames> <out.ppm> [input file]
  local extra=()
  [ -n "${4:-}" ] && extra=(--input "$4")
  "$BIN" --frames "$2" --screenshot "$3" "${extra[@]}" "roms/$1" >/dev/null 2>&1
}

m1() {
  if cargo build --workspace >/dev/null 2>&1 && [ -x "$BIN" ]; then
    pass M1 "cargo build --workspace ok, $BIN exists"
  else
    fail M1 "cargo build failed or $BIN missing"
  fi
}

m_logo() { # <milestone> <rom base name>
  local m=$1 rom=$2 out
  [ -f "roms/$rom.ch8" ] || { fail "$m" "roms/$rom.ch8 missing"; return; }
  if [ ! -x "$BIN" ]; then fail "$m" "$BIN missing"; return; fi
  out=$(mktemp "/tmp/chip8-$m.XXXXXX.ppm") || { fail "$m" "mktemp failed"; return; }
  run "$rom.ch8" 60 "$out" || { fail "$m" "run --frames 60 exited nonzero"; rm -f "$out"; return; }
  nonblank "$out" || { fail "$m" "frame blank or not 64x32 P6"; rm -f "$out"; return; }
  golden "$rom" "$out" || { fail "$m" "$GOLDEN_NOTE"; rm -f "$out"; return; }
  pass "$m" "non-blank 64x32 frame; $GOLDEN_NOTE"
  rm -f "$out"
}

m4() { # Timendus 3-corax+, 4-flags, 5-quirks: exit 0, non-blank, golden if present
  local rom out
  [ -x "$BIN" ] || { fail M4 "$BIN missing"; return; }
  for rom in 3-corax+ 4-flags 5-quirks; do
    [ -f "roms/$rom.ch8" ] || { fail M4 "roms/$rom.ch8 missing"; continue; }
    out=$(mktemp "/tmp/chip8-M4-$rom.XXXXXX.ppm")
    run "$rom.ch8" "${SUITE_FRAMES:-5000}" "$out" || { fail M4 "$rom run exited nonzero"; rm -f "$out"; continue; }
    nonblank "$out" || { fail M4 "$rom frame blank"; rm -f "$out"; continue; }
    golden "$rom" "$out" || { fail M4 "$rom $GOLDEN_NOTE"; rm -f "$out"; continue; }
    pass M4 "$rom non-blank; $GOLDEN_NOTE"
    rm -f "$out"
  done
  # 5-quirks test BODY reference ratchet (2.12c-iii-d-5e-ii): the old cmp pin
  # against roms/ref/5-quirks-result.ppm was recorded from OUR OWN output and
  # pins a screen known wrong (row-4 ERR marks), so it gives partial fixes no
  # signal. Compute the 2.12a sampled-px diff of the fresh body frame vs
  # roms/ref/quirks-ref.png (the suite's quirks.png, persisted by 5e-i-1) and
  # FAIL only when the diff EXCEEDS quirks-ratchet.min; print the diff every
  # run. Lower the ratchet in the same commit as a shrinking fix, never raise
  # (same discipline as evidence.min/goldens.min). At diff 0 the arm equals
  # the old cmp pin and i-2b re-records the golden; the 4-flags arm keeps its
  # cmp form until re-verify 2.12a measures it vs the suite's flags.png.
  local in=roms/inputs/quirks-body.txt out_res
  local ref=roms/ref/quirks-ref.png ratchet=quirks-ratchet.min
  [ -f "$in" ] || { fail M4 "no scripted body input $in"; return; }
  out_res=$(mktemp /tmp/chip8-M4-5-quirks-result.XXXXXX.ppm)
  run 5-quirks.ch8 "${SUITE_FRAMES:-5000}" "$out_res" "$in" || { fail M4 "5-quirks result run exited nonzero"; rm -f "$out_res"; return; }
  nonblank "$out_res" || { fail M4 "5-quirks result frame blank"; rm -f "$out_res"; return; }
  if [ ! -f "$ref" ]; then
    pass M4 "5-quirks result screen non-blank; reference ratchet SKIP ($ref absent)"
    rm -f "$out_res"
    return
  fi
  local diff rmin
  diff=$(quirks_ref_diff "$out_res" "$ref") || { fail M4 "5-quirks-result reference diff failed to compute"; rm -f "$out_res"; return; }
  rmin=0
  [ -f "$ratchet" ] && rmin=$(cat "$ratchet")
  if [ "$diff" -gt "$rmin" ]; then
    fail M4 "5-quirks-result reference diff $diff > quirks-ratchet.min=$rmin"
    rm -f "$out_res"
    return
  fi
  pass M4 "5-quirks result screen non-blank; reference diff $diff <= quirks-ratchet.min=$rmin"
  rm -f "$out_res"
}

m5() { # Keypad: scripted input drives all 16 keys; input-vs-no-input liveness + golden
  local in=roms/inputs/keypad.txt out_a out_b
  [ -f "$in" ] || { fail M5 "no scripted input $in yet"; return; }
  [ -x "$BIN" ] || { fail M5 "$BIN missing"; return; }
  out_a=$(mktemp /tmp/chip8-M5a.XXXXXX.ppm); out_b=$(mktemp /tmp/chip8-M5b.XXXXXX.ppm)
  run 6-keypad.ch8 5000 "$out_a" "$in" || { fail M5 "run with --input exited nonzero"; rm -f "$out_a" "$out_b"; return; }
  nonblank "$out_a" || { fail M5 "final frame blank"; rm -f "$out_a" "$out_b"; return; }
  run 6-keypad.ch8 5000 "$out_b" || { fail M5 "no-input run exited nonzero"; rm -f "$out_a" "$out_b"; return; }
  cmp -s "$out_a" "$out_b" && { fail M5 "no liveness: input run identical to no-input run"; rm -f "$out_a" "$out_b"; return; }
  golden 6-keypad "$out_a" || { fail M5 "$GOLDEN_NOTE"; rm -f "$out_a" "$out_b"; return; }
  pass M5 "keypad run ok, input differs from no-input; $GOLDEN_NOTE"
  rm -f "$out_a" "$out_b"
}

m6() { # Beep: run N frames without error; M6 PASS also requires the 3.3a-i assertion
  local out
  [ -f roms/7-beep.ch8 ] || { fail M6 "roms/7-beep.ch8 missing"; return; }
  [ -x "$BIN" ] || { fail M6 "$BIN missing"; return; }
  out=$(mktemp /tmp/chip8-M6.XXXXXX.ppm)
  run 7-beep.ch8 600 "$out" || { fail M6 "run exited nonzero"; rm -f "$out"; return; }
  # M6 is exit-0-only weakness (Watch/LESSONS): require the real-ROM assertion from
  # 3.3a-i — chip8-core/tests/beep_rom.rs (st non-zero + sound flag set on 7-beep.ch8).
  # The ROM exists (checked above), so the test cannot skip vacuously.
  if ! cargo test -p chip8-core --test beep_rom >/dev/null 2>&1; then
    fail M6 "beep_rom assertion failed (cargo test -p chip8-core --test beep_rom)"
    rm -f "$out"; return
  fi
  pass M6 "7-beep ran 600 frames, exit 0; beep_rom st+sound assertion passed"
  rm -f "$out"
}

m7() { # Games: non-blank title frame; frame after scripted input differs
  local game in title live
  [ -x "$BIN" ] || { fail M7 "$BIN missing"; return; }
  for game in br8kout danm8ku; do
    [ -f "roms/$game.ch8" ] || { fail M7 "roms/$game.ch8 missing"; continue; }
    in="roms/inputs/$game.txt"
    [ -f "$in" ] || { fail M7 "$game: no scripted input $in yet"; continue; }
    title=$(mktemp "/tmp/chip8-M7-$game-title.XXXXXX.ppm")
    live=$(mktemp "/tmp/chip8-M7-$game-live.XXXXXX.ppm")
    run "$game.ch8" 60 "$title" || { fail M7 "$game title run failed"; rm -f "$title" "$live"; continue; }
    nonblank "$title" || { fail M7 "$game title blank"; rm -f "$title" "$live"; continue; }
    run "$game.ch8" 600 "$live" "$in" || { fail M7 "$game input run failed"; rm -f "$title" "$live"; continue; }
    cmp -s "$title" "$live" && { fail M7 "$game frame unchanged after input"; rm -f "$title" "$live"; continue; }
    golden "$game" "$live" || { fail M7 "$game $GOLDEN_NOTE"; rm -f "$title" "$live"; continue; }
    pass M7 "$game title non-blank, gameplay differs; $GOLDEN_NOTE"
    rm -f "$title" "$live"
  done
}

m8() { # TUI smoke: Esc on stdin exits cleanly with output
  local out
  [ -x "$BIN" ] || { fail M8 "$BIN missing"; return; }
  out=$(mktemp /tmp/chip8-M8.XXXXXX.txt)
  if ! printf '\x1b' | timeout 10 "$BIN" --tui roms/danm8ku.ch8 >"$out" 2>&1; then
    fail M8 "tui run failed or did not exit on Esc"; rm -f "$out"; return
  fi
  [ -s "$out" ] || { fail M8 "tui produced no output"; rm -f "$out"; return; }
  pass M8 "tui rendered and exited cleanly on Esc"
  rm -f "$out"
}

m9() { # Evidence ratchet: scripts/evidence.sh must exist and exit 0
  if [ ! -x scripts/evidence.sh ]; then fail M9 "scripts/evidence.sh missing"; return; fi
  if scripts/evidence.sh >/dev/null 2>&1; then
    pass M9 "evidence.sh exit 0 (evidence.min ratchet ok)"
  else
    fail M9 "evidence.sh failed"
  fi
}

m1
m_logo M2 1-chip8-logo
m_logo M3 2-ibm-logo
m4
m5
m6
m7
m8
m9

echo "----"
[ "$FAILS" -eq 0 ] && { echo "all milestones PASS"; exit 0; }
echo "$FAILS milestone(s) FAIL"; exit 1