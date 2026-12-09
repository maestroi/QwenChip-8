# ACCEPTANCE.md — how to judge the CHIP-8 goal (don't trust claims)
State when written: bootstrap-only — no Cargo.toml, roms/, scripts/ or reference
images; verify.sh exists, exits 0 "no Cargo.toml yet". [known]
## (1) What the target is (what GOAL.md names)
- `chip8-core` (Rust library) + `chip8-cli` (binary), one cargo workspace. [known]
- Test ROMs in `roms/`: Timendus chip8-test-suite — IBM logo, corax+ opcodes,
  flags, quirks, keypad, beep. Community CHIP-8 test ROMs, each renders an
  "all pass" screen. Listed by GOAL.md; files not in the repo. [known]
- Game ROM: one freely licensed CHIP-8 game from the CHIP-8 Archive — a
  Space-Invaders-style shooter or Snake. Ruled: `roms/danm8ku.ch8` (CC0
  bullet-hell shooter, committed; `br8kout.ch8` fallback). [known]
- `roms/LICENSES.md`, `keys.txt` scripted input (frame + key press/release),
  `scripts/evidence.sh` + `evidence.min` ratchet, golden frames: required by
  GOAL.md, none exist yet. No .nes ROMs anywhere; CHIP-8 only. [known]
## (2) Milestones, first run → done
1. Builds: `./verify.sh` exits 0 (build/test/clippy/fmt). [known: verify.sh]
2. Test ROMs pass: each runs headless, renders its pass screen. IBM logo ROM:
   big IBM letters (three bars per letter) top, tests run, "PASS" text appears
   bottom when done. [from memory]  corax+/flags/quirks/keypad/beep: tests run,
   pass text at bottom; exact wording/positions [unsure]. Check:
   `bash scripts/evidence.sh` exits 0, compares final 64x32 frames vs references
   / raises ratchet. [known req]
3. Game runs: title screen first — Space Invaders: title text, invader sprite
   rows mid-screen, player ship near bottom; Snake: score + block snake
   [from memory]. After `--input keys.txt` scripted moves/shot, the gameplay
   frame must DIFFER from the title frame, be non-blank, match golden frames.
   Check: evidence.sh frame compare; liveness = frame-after ≠ frame-before.
4. Terminal play: `chip8-cli --tui roms/<game>.ch8` shows 64x32 half-blocks,
   keys 1234/QWER/ASDF/ZXCV, ~60 Hz, ~500-700 instr/s, Esc exits, SSH.
   Check: human observation. [known req]
5. Headless: `chip8-cli --frames N --screenshot out.ppm` exits 0, writes frame.
   Check: exit 0 + out.ppm exists, 64x32 PPM.
## (3) Ground truth outside the code
- ROMs are committed in `roms/` on purpose (HINTS.md §1 human ruling; do NOT
  gitignore): the six Timendus test ROMs (GPL-3.0) plus games `br8kout.ch8`
  and `danm8ku.ch8` (CC0), sources in `roms/LICENSES.md`; M3 game ruled as
  `danm8ku`. CHIP-8 ROMs are raw programs, no header — `xxd -l 16` shows
  instruction bytes only, cannot identify a ROM. [known]
- Timendus suite: github.com/Timendus/chip8-test-suite. [from memory]
- Golden frames: git-dir/openloop-evidence/ (frame.ppm, evidence.txt); no
  reference images exist yet. [known]
Verdict rule (GOAL.md): met only when `scripts/evidence.sh` runs green on real
ROMs with real frame comparison, output pasted into NOTES.md; a blank frame or
colour count alone is never proof. [known]