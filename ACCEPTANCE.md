# ACCEPTANCE.md — deciding if GOAL.md is REALLY met (written 2026-12-10)

Target: CHIP-8 emulator, Rust workspace `chip8-core` (lib) + `chip8-cli` (binary). CHIP-8 = 1970s virtual machine: 64x32 monochrome screen, 16 keys (1234/QWER/ASDF/ZXCV), programs start at 0x200.
Files GOAL.md refers to: `roms/` (test + game ROMs, git-ignored), `roms/LICENSES.md`, `scripts/evidence.sh`, `verify.sh`, `NOTES.md`, golden frames / reference images (to be recorded).
State at writing [known: ls]: no Cargo.toml, no scripts/, no reference images, no keys.txt — none of the goal's artifacts exist yet.

## ROM inventory (roms/LICENSES.md [known], headers xxd -l 16 [known])
- roms/1-chip8-logo.ch8 (260 B): Timendus test-suite ROM 1, draws the CHIP-8 logo. GPL-3.0. Header: `00e0` = cls, then sprite loads — no fixed ROM header format, first bytes are plain code.
- roms/2-ibm-logo.ch8 (132 B): test ROM 2, IBM logo. Same shape.
- roms/3-corax+.ch8 (997 B): test ROM 3, opcodes (corax+ suite). Starts `120a 00ee` (call/ret pair) as expected for a test ROM.
- roms/4-flags.ch8 (1055 B), 5-quirks.ch8 (3232 B), 6-keypad.ch8 (913 B): flag/quirks/keypad tests. 5 and 6 share the same first 16 bytes [known: xxd] but differ in size.
- roms/7-beep.ch8 (110 B): beep-flag test (beep tracked as a flag, no sound — non-goal).
- roms/br8kout.ch8 (199 B): Br8kout, breakout clone by SharpenedSpoon, paddle moved with A/D. CC0.
- roms/danm8ku.ch8 (1319 B): Danm8ku, bullet-hell shooter by buffi. CC0. Source: github.com/Timendus/chip8-test-suite and github.com/JohnEarnest/chip8Archive [known: LICENSES.md].

## Milestones, in order (one per line)
M1: `cargo build --workspace` exits 0 and `chip8-cli` exists; nothing on screen yet — check: `cargo build && ls target/debug/chip8-cli` shows the binary.
M2: IBM logo renders: `chip8-cli --frames 60 --screenshot out.ppm roms/2-ibm-logo.ch8` exits 0, out.ppm is 64x32, mostly black with a centered "IBM" logo (~3-px-wide block letters, white pixels, mid-screen), stable across frames — appearance [from memory]; check: `xxd`/image diff vs a recorded reference, must be non-blank (not all-black).
M3: CHIP-8 logo renders: same command on roms/1-chip8-logo.ch8 shows centered "CHIP-8" text [from memory]; check: pixel-match vs recorded golden frame.
M4: Opcode tests pass: roms/3-corax+.ch8, 4-flags.ch8, 5-quirks.ch8 run to their documented all-pass screen — the Timendus suite ends in an "OKAY"-style pass message (or an error string on failure) [from memory; exact text per ROM: unsure]; check: compare final frame to a recorded reference image, 100% pixel match.
M5: Keypad test passes: roms/6-keypad.ch8 shows pressed keys as glyphs along the top of the screen when scripted keys are injected [from memory]; check: frame with scripted presses differs from frame without them, and matches reference.
M6: Beep test passes: roms/7-beep.ch8 runs; beep is tracked as a flag only [known from GOAL]; check: documented pass screen matches reference [exact pass output: unsure].
M7: A game runs headless: `chip8-cli --frames N --screenshot game.ppm roms/br8kout.ch8` shows non-blank gameplay — breakout: paddle near bottom, brick rows above, a ball [from memory]; danm8ku: shooter sprites/bullets [from memory]; check: pixel-match vs golden frames, and a frame after `--input keys.txt` scripted moves differs from one before (proof of life).
M8: Terminal play: `chip8-cli --tui roms/br8kout.ch8` draws 64x32 with unicode half-blocks, ~60 Hz timers, 500-700 instructions/s, 1234/QWER/ASDF/ZXCV keys move the paddle/ball, Esc exits cleanly, works over SSH [from memory of the goal's description]; check: interactive run, timed exit, no crash.
M9: Evidence ratchet: `scripts/evidence.sh` exists, saves frame.ppm + evidence.txt into `.git/openloop-evidence/`, compares against a reference, fails on regression; `verify.sh` calls it; real output pasted into NOTES.md; check: `sh verify.sh` exits 0 with that output shown.

## Ground truth outside the code
- ROMs + licences: roms/ with LICENSES.md [known]. Test ROM pass screens are documented upstream (Timendus README) but no reference images exist in this repo yet [known: ls found none] — they must be recorded before M2-M7 can be judged.
- ROM bytes themselves are ground truth: `xxd -l 16 roms/*.ch8` output above [known]; no NES-style headers, so no name can be decoded from bytes — identities come from LICENSES.md [known] and CHIP-8 general knowledge [from memory].
- Nothing in this repo yet proves any milestone [known]; treat every M-line as open until real command output exists.