# ACCEPTANCE.md — is the GOAL really met?

Goal: Rust CHIP-8 emulator (chip8-core + chip8-cli) passing Timendus test ROMs, running games
headlessly, playable in a terminal. Repo is built: cargo workspace chip8-core + chip8-cli,
headless runner wired; M1-M3/M5/M6/M9 green (M5 via 3.2b-ii input-vs-no-input liveness + golden;
M6 strengthened in 3.3/3.3a — m6 now requires the real-ROM beep_rom st+sound assertion),
M4 NOT fully met: the 5-quirks result screen differs from the suite's quirks.png by 24/656
sampled px (rows y16-19 only, extra content x50-57; rows 1/2/3/5/6 == ref after the d-5c
flips; diagnosis = PLAN 2.12c-iii-d-5d-i-1) and the 4-flags golden is stale at 99% since the
d-5c shift_vy_into_vx flip (verification vs the suite's flags screen = PLAN re-verify 2.12a);
M7/M8 pending (no input files / no TUI) [2026-12-10 lead re-check, second run post-5e-ii —
authoritative: evidence 1560>=1560 verify: OK; check-milestones "4 milestone(s) FAIL" = M4
4-flags 99% (stale since d-5c; re-verify 2.12a-1/2 pending) + M7x2 + M8; the 5-quirks-result
arm now PASSES its reference ratchet at diff 24 <= quirks-ratchet.min=24 (converted from the
self-recorded cmp pin in 5e-ii) so M4 quirks stays unmet until diff 0; M1/M2/M3/M4-corax/
M4-quirks-menu/M5/M6/M9 PASS]. Third re-check 2026-12-10 (post-2.12a-0a): same 4 FAILs
(evidence 1560>=1560 OK; check-milestones "4 milestone(s) FAIL"); NEW: br8kout/danm8ku
60-frame headless runs exit 0 with non-blank frames (300/247 lit px) — the games boot,
MVP is not correctness-blocked; PLAN 2.12a-0c is the new top unchecked increment.

## 1. What the target is
- roms/1-chip8-logo.ch8 … 7-beep.ch8: Timendus chip8-test-suite tests 1–7, GPL-3.0 [known: LICENSES.md].
  CHIP-8 ROMs have no header — first bytes are opcodes; 1-chip8-logo starts 00E0 (CLS) [known: xxd].
- Names: 1 logo, 2 IBM logo, 3 corax+ (opcodes), 4 flags, 5 quirks, 6 keypad, 7 beep [known].
- roms/br8kout.ch8: Br8kout, a Breakout clone (SharpenedSpoon), paddle keys A/D, CC0 [known].
- roms/danm8ku.ch8: Danm8ku, a bullet-hell shooter (buffi), CC0 [known].
- GOAL names "Space Invaders-style shooter or Snake"; what is actually in roms/ is Br8kout + Danm8ku [known].

## 2. Milestones, in order
M1: `cargo build --workspace` exits 0, produces target/debug/chip8-cli [known TOOLS.md].
M2: `cargo run --bin chip8-cli -- --frames 60 --screenshot out.ppm roms/1-chip8-logo.ch8` exits 0,
   writes a non-blank 64x32 PPM showing the CHIP-8 logo [from memory: monochrome 64x32, bright pixels
   on black; exact pixels — compare to upstream suite screenshot; unsure].
M3: same command on 2-ibm-logo.ch8 (starts 00E0, draws at 0x22A [known xxd]); shows three-bar IBM
   letters [from memory]; compare against upstream reference.
M4: 3-corax+, 4-flags, 5-quirks each render the suite's documented pass screen, no failure text
   [from memory: suite prints error text on fail; exact pass screens live upstream — unsure].
   5-quirks decides the quirk configuration [known GOAL].
M5: 6-keypad.ch8 shows a 4x4 grid of the 16 keys, waits for each press, finishes only after all 16
   [from memory]. Check: scripted --input; frame must change between presses [known GOAL].
M6: 7-beep.ch8 runs N frames without error; beep flag tracked, no audio [known GOAL].
   Green as of 2026-12-10: 3.3 (sound flag driven by FX15/FX18) and 3.3a (m6 requires the
   beep_rom real-ROM st+sound assertion, seen FAILing when the sound lines are removed)
   landed; the 2026-12-09 "exit-0 only" ruling is discharged [ruling 2026-12-10 lead].
M7: game title-screen frame, then a frame after scripted input differs, non-blank, matches golden
   [known GOAL rule]. Br8kout: brick rows up top, paddle at bottom, move with A/D [from memory].
M8: `chip8-cli --tui roms/danm8ku.ch8` draws 64x32 with half-blocks, 1234/QWER/ASDF/ZXCV layout,
   ~60 Hz, exits cleanly on Esc, works over SSH [known GOAL].
M9: scripts/evidence.sh writes frame.ppm + evidence.txt under .git/openloop-evidence/ and fails if
   worse than evidence.min; real output pasted into NOTES.md [known GOAL; landed — evidence.min=1560, exit 0 verified].

## 3. Ground truth outside the code
- roms/LICENSES.md records sources and licences [known]. Upstream: github.com/Timendus/
  chip8-test-suite (documented pass screens), github.com/JohnEarnest/chip8Archive (CC0 games) [known].
- Goldens recorded in roms/ref/ for 1-chip8-logo, 2-ibm-logo, 3-corax+, 4-flags, 5-quirks and
  5-quirks-result; logo/ibm/corax+/quirks-menu byte-match fresh runs (2026-12-10), but 4-flags
  (99%) and 5-quirks-result (96%) are stale after the d-5c quirk flips. Both result goldens are
  SELF-CONSISTENT only (our frame vs our own recording): the 5-quirks-result frame differs from
  the suite's documented quirks.png by 24/656 sampled px (rows y16-19, extra content x50-57;
  bg (153,102,1)=#996601), so M4 quirks is not met — fix chain = PLAN 2.12c-iii-d-5d-i-1/i-2
  + re-verify 2.12a (flags vs the suite's flags screen); game goldens pending 4.x
  [known: 2026-12-10 lead runs + NOTES d-5c].
- Discrepancy: GOAL says roms/ is git-ignored, but .gitignore has no roms entry [known].