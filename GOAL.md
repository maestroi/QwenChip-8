# Goal

# Goal
A CHIP-8 emulator in Rust (cargo workspace: `chip8-core` library + `chip8-cli` binary) that passes the community test ROMs and runs real games, verifiable headlessly and playable in a terminal over SSH.

## Success looks like
1. Test ROMs pass: the Timendus chip8-test-suite ROMs (IBM logo, corax+ opcodes, flags, quirks, keypad, beep) in `roms/` each render their documented "all pass" screen. The check runs the ROM headless for a fixed number of frames and compares the final 64x32 frame to a reference image or a golden frame hash recorded once.
2. A game runs: a freely licensed game ROM from the CHIP-8 Archive (a Space-Invaders-style shooter or Snake) in `roms/` runs with a scripted input file (`--input keys.txt`: frame number + key press/release) and its title screen and a later gameplay frame (after scripted moves and a shot) are DIFFERENT, non-blank, and match recorded golden frames.
3. Terminal play: `chip8-cli --tui roms/<game>.ch8` draws the 64x32 screen with unicode half-blocks in the terminal, reads the keyboard (the standard 1234/QWER/ASDF/ZXCV layout), runs at ~60 Hz timers and ~500-700 instructions/s, and exits cleanly on Esc. Works over SSH.
4. `--frames N --screenshot out.ppm` runs headless with no terminal and no window, exits 0, and writes the frame; this is what the checks use.

## Non-goals
Sound output (just track the beep flag), SUPER-CHIP/XO-CHIP, a GUI window, debugger UI.

## Constraints
- Evidence rule: nothing counts as working until a command's real output is shown (the evidence script runs a ROM headless and compares frames; a solid-blank frame or a colour count alone is never proof).
- Make the quirks configurable (shift, load/store increment, jump-with-offset, vF reset, wrap/clip) with the test suite's defaults; the quirks test ROM decides.
- Roms: only freely licensed ones; record each ROM's source and licence in `roms/LICENSES.md`.
- No unsafe, no external emulation crates; terminal and image output may use small std-only code.
- Never commit build output or binaries (.gitignore).

Evidence rule (most important): nothing counts as working because a test passes or a note says so. Before any feature work, create scripts/evidence.sh and run it from verify.sh. It must run the program on a known input, save a result image/text into "$(git rev-parse --git-dir)/openloop-evidence/" (frame.ppm and evidence.txt), and fail when the result is worse than the number in evidence.min (a ratchet: raise it, never lower it). Never mark an increment done without pasting real output of that script into NOTES.md. A colour count alone proves nothing (noise has many colours): wherever a reference exists, compare against it and ratchet the match (a reference image in roms/ gives a pixel-match percentage; a test ROM gives its own pass/fail text), and prove the program is alive (a frame after scripted input must differ from the frame before it). Never claim a game 'plays' without those. Test ROMs and game ROMs live in roms/ (git-ignored); never commit them.
