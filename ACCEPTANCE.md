# ACCEPTANCE.md — is the GOAL really met?

Goal: Rust CHIP-8 emulator (chip8-core + chip8-cli) passing Timendus test ROMs, running games
headlessly, playable in a terminal. Repo is built: cargo workspace chip8-core + chip8-cli,
headless runner wired; M1-M4/M9 green, M5/M6/M7/M8 pending (M6: exit-0 criterion only until
PLAN 3.3/3.3a lands the flag/decrement assertion; M5/M7: no input files; M8: no TUI)
[2026-12-09 lead re-check: all 5 golden cmps PASS byte-identical, evidence 1560>=1560, quirks-exit-menu 936 bytes].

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
   Not green yet: check-milestones m6 passes on exit 0 only — flag/decrement assertion
   lands in PLAN 3.3/3.3a; do not claim M6 met until then [ruling 2026-12-09].
M7: game title-screen frame, then a frame after scripted input differs, non-blank, matches golden
   [known GOAL rule]. Br8kout: brick rows up top, paddle at bottom, move with A/D [from memory].
M8: `chip8-cli --tui roms/danm8ku.ch8` draws 64x32 with half-blocks, 1234/QWER/ASDF/ZXCV layout,
   ~60 Hz, exits cleanly on Esc, works over SSH [known GOAL].
M9: scripts/evidence.sh writes frame.ppm + evidence.txt under .git/openloop-evidence/ and fails if
   worse than evidence.min; real output pasted into NOTES.md [known GOAL; landed — evidence.min=1560, exit 0 verified].

## 3. Ground truth outside the code
- roms/LICENSES.md records sources and licences [known]. Upstream: github.com/Timendus/
  chip8-test-suite (documented pass screens), github.com/JohnEarnest/chip8Archive (CC0 games) [known].
- Goldens recorded in roms/ref/ for 1-chip8-logo, 2-ibm-logo, 3-corax+, 4-flags and 5-quirks
  (all byte-match fresh runs, lead re-check 2026-12-09); the 5-quirks golden is MENU-only — the
  result screen is pending 2.12c-ii/iii; game goldens pending 4.x [known: ls roms/ref/ + cmp].
- Discrepancy: GOAL says roms/ is git-ignored, but .gitignore has no roms entry [known].