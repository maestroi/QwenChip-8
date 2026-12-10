# ACCEPTANCE.md — judging whether GOAL.md is REALLY met

## (1) Targets named by the goal
- `chip8-cli --tui ROM` — the emulator binary: 64x32 screen in the terminal via unicode half-blocks, works over SSH; Esc exits cleanly. [known: GOAL.md]
- `roms/br8kout.ch8` (199 B; first bytes `12 9f` = jump 0x29F [known: xxd]) — Br8kout, a breakout clone by SharpenedSpoon, CC0; paddle moves with keys A and D. [known: roms/LICENSES.md]
- `roms/danm8ku.ch8` (1319 B; first bytes `14 e2` = jump 0x4E2 [known: xxd]) — Danm8ku, a bullet-hell shooter by buffi, CC0; title, starts on a key press, player moves and shoots. [known: roms/LICENSES.md + GOAL.md]
- `roms/1-chip8-logo.ch8` … `7-beep.ch8` (sizes 260/132/997/1055/3232/913/110 B [known: stat]) — Timendus chip8-test-suite, GPL-3.0, unmodified fixtures. [known: roms/LICENSES.md] Required to pass: 2 IBM logo, 3 corax+ (opcode tests), 4 flags. 5-quirks is a non-goal. [known: GOAL.md/TOOLS.md]
- Test input `keys.txt` (frame number + key press/release) — does not exist yet; syntax is implementation-defined and must be documented. [known: GOAL.md/TOOLS.md]
- Reference images — none exist in `roms/` [known: find lists only .ch8 + LICENSES.md]. GOAL.md's "reference image gives a pixel-match percentage" only applies if one is added (and licensed).

## (2) Milestones, in order
M1: Workspace builds. A person runs `cargo build --workspace` and sees `chip8-core` (lib) + `chip8-cli` (bin) compile with no errors, then `./verify.sh` prints "PASS: format, build, tests, clippy". Lead run 2026-12-10: `./verify.sh` exits 0 on the lib-only workspace (WS1a); chip8-cli is not a member yet (WS1b), so M1 is half met. [known: verify.sh]
M2: Headless frame written. `chip8-cli --frames 10 --screenshot out.ppm roms/1-chip8-logo.ch8` exits 0 and writes a 64x32 PPM showing the CHIP-8 block logo [from memory]. Check: `echo $?` is 0; `head -c 2 out.ppm` shows a PPM magic (P3 or P6).
M3: IBM logo ROM passes. Screen shows the pixel-font "IBM" logo, then its documented text line [from memory: exact pass wording not verified from ROM bytes — ground truth is github.com/Timendus/chip8-test-suite, listed in LICENSES.md]. Check: headless screenshot of `roms/2-ibm-logo.ch8`, a person reads the logo/text, or compares with a reference captured from a known-good emulator.
M4: corax+ (3) and flags (4) show their documented pass screens [from memory: opcode/flag test output; exact wording unsure]. Check: as M3 for both ROMs.
M5: Br8kout plays in the TUI over SSH. A person sees the title screen [from memory/unsure: exact title art unverified], a key starts play [from memory], then a paddle near the bottom of the black 64x32 screen slides left/right with A/D, a ball bounces off paddle/walls, a block of bricks near the top loses rows when hit, and a score digit changes; Esc restores the terminal. Check: `cargo run -p chip8-cli -- --tui roms/br8kout.ch8` (person confirms); headless: two `--screenshot` runs with a keys.txt pressing A or D between frames differ in the paddle region [known: GOAL.md].
M6: Danm8ku plays. Title shown, starts on a key press, then the player ship moves and fires while enemy bullets fill the screen [from memory: genre detail; exact layout unsure]. Check: `--tui roms/danm8ku.ch8` plus headless frames differing after scripted input [known: GOAL.md].
M7: Evidence ratchet exists and holds. `scripts/evidence.sh` writes `.git/openloop-evidence/frame.ppm` + `evidence.txt`, compares against `evidence.min`, and fails if the result is worse; real output is pasted into NOTES.md; `./verify.sh` runs it. Check: `sh scripts/evidence.sh && echo OK` prints OK; temporarily lowering evidence.min makes it fail (ratchet is real). [known: GOAL.md]
Also required at done: quirks defaults chosen and documented, ~60 Hz / 500–700 IPS, no unsafe, no external emulation crates, nothing built committed. [known: GOAL.md]

## (3) Ground truth outside the code
- `roms/LICENSES.md` — sources/licences of every ROM, and "Br8kout paddle: A and D". [known: read]
- Test-suite pass screens — authoritative text lives in github.com/Timendus/chip8-test-suite (linked from LICENSES.md); not verifiable from the repo bytes alone (strings in the ROMs look like encoded font data, not plain text [known: tr/grep pass]). Exact pass wording: [unsure].
- No reference images and no keys.txt exist yet; anything a later reader compares against must be created, licensed, and committed by the project itself. [known]
