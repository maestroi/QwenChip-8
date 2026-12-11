# Goal
A CHIP-8 emulator in Rust (cargo workspace: `chip8-core` library + `chip8-cli` binary) that plays the games in `roms/` in a terminal, over SSH, well enough that a person can sit down and play Br8kout.

## Success looks like
1. Br8kout plays in the terminal: `chip8-cli --tui roms/br8kout.ch8` draws the 64x32 screen with unicode half-blocks, the paddle moves with the keys, the ball bounces, bricks disappear when hit and the score changes. Esc exits cleanly and restores the terminal. Works over SSH.
2. Danm8ku plays the same way: `chip8-cli --tui roms/danm8ku.ch8` shows its title, starts on a key press, the player moves and shoots.
3. Headless checks prove it without a person: `chip8-cli --frames N --screenshot out.ppm [--input keys.txt] ROM` runs with no terminal, exits 0 and writes the frame (`keys.txt`: frame number + key press/release). For each game: the title frame is non-blank, and a frame after scripted input differs from the frame before it in the way the game should (for Br8kout: the paddle moved).
4. The core opcodes are right: the IBM logo, corax+ (opcodes) and flags test ROMs in `roms/` show their documented pass screen. These are the diagnostic tools when a game misbehaves.

## Non-goals
Cycle accuracy, passing the quirks test ROM (`5-quirks.ch8`) exactly, sound output (just track the beep flag), SUPER-CHIP/XO-CHIP, a GUI window, a debugger UI.

## Constraints
- Quirks: configurable (shift, load/store increment, jump-with-offset, vF reset, wrap/clip), with defaults that make the games in `roms/` play correctly. Document the chosen defaults; do not chase the quirks test ROM.
- About 60 Hz timers and roughly 500-700 instructions per second.
- Evidence rule: nothing counts as working until a command's real output is shown (a solid-blank frame or a colour count alone is never proof).
- Roms: only freely licensed ones; each ROM's source and licence is in `roms/LICENSES.md`.
- No unsafe, no external emulation crates; terminal and image output may use small std-only code.
- Never commit build output or binaries (.gitignore).

Evidence rule (most important): nothing counts as working because a test passes or a note says so. Before any feature work, create scripts/evidence.sh and run it from verify.sh. It must run the program on a known input, save a result image/text into "$(git rev-parse --git-dir)/openloop-evidence/" (frame.ppm and evidence.txt), and fail when the result is worse than the number in evidence.min (a ratchet: raise it, never lower it). Never mark an increment done without pasting real output of that script into NOTES.md. A colour count alone proves nothing (noise has many colours): wherever a reference exists, compare against it and ratchet the match (a reference image in roms/ gives a pixel-match percentage; a test ROM gives its own pass/fail text), and prove the program is alive (a frame after scripted input must differ from the frame before it). Never claim a game 'plays' without those.
