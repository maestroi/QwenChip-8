# ACCEPTANCE.md — is the GOAL.md goal REALLY met? (read-only checks, no trust)

Target [known, GOAL.md + ls]: a Rust cargo workspace `chip8-core` + `chip8-cli` (binary `chip8-cli`),
a CHIP-8 emulator played in the terminal. ROMs [known, roms/LICENSES.md]: Timendus chip8-test-suite
fixtures 1-chip8-logo…7-beep.ch8 (GPL-3.0) and, from chip8Archive (CC0), br8kout.ch8 (Breakout-style
brick game, SharpenedSpoon) and danm8ku.ch8 (bullet-dodging game, buffi). [known via xxd -l 16] all
.ch8 files begin with program code, not a header (e.g. br8kout starts `12 9f` = jump to 0x29f);
CHIP-8 ROMs load at 0x200 [ruled by LESSONS/chip8-core: br8kout's leading JP only lands on
code at 0x200; the earlier "0x0000" note was wrong]. No reference images exist in this repo [known, find];
ground truth is the URLs in REFERENCES.md (fetched, not vendored).

M1: Workspace builds — root `Cargo.toml` with members chip8-core/chip8-cli exists and `./verify.sh`
prints `PASS: fmt, build, tests, clippy`, exit 0. (Today it fails: no Cargo.toml [known, verify.sh/TOOLS.md].)
M2: ROM list — `chip8-cli` with no args opens a full-screen list of the ROMs in `roms/`, each with
title + one-line how-to-play; arrow keys move, Enter starts, Esc/q quits leaving the terminal exactly
as before (cursor visible, echo on, clean prompt).
M3: Br8kout plays — `chip8-cli roms/br8kout.ch8`: game fills 64 columns x 16 half-block rows + status
line, centred; paddle near the bottom slides with A/D, ball bounces off walls/paddle/bricks, bricks
disappear when hit; brisk motion, not a slideshow. [ruled 2026-12-11: GOAL success #1's "the score
changes" is dropped — br8kout has no score display (QA-verified against the ROM, programs.json and the
reference gif); M3 means the paddle/ball/bricks/motion behaviours, proven by `./check.sh m3`]
[from memory: Breakout layout — brick rows upper half, paddle/ball below; GOAL.md confirms A/D, 7 inst/frame]
M4: Danm8ku plays — title screen with the title drawn in blocks [from memory, exact look unsure]; a
key press starts it; the ship moves with W A S D and bullet waves appear; after a hit it waits for a
key again. [from memory for visuals; GOAL.md confirms WASD, 1000 inst/frame, key waits]
M5: Test ROMs pass — 2-ibm-logo draws the IBM logo; 3-corax+ and 4-flags end on an all-checkmarks
pass screen; 6-keypad shows a grid of the 16 hex keys and each lights when pressed on the COSMAC VIP
map (1234/QWER/ASDF/ZXCV). [from memory of the Timendus suite; GOAL.md requires only 2,3,4,6 —
1-chip8-logo and 7-beep are present but not in the success list]. Compare against the pictures in
REFERENCES.md (ibm-logo.png, corax+.png, flags.png — not in repo [known]).
M6: Headless proof — `chip8-cli --headless --frames N --screenshot out.ppm [--keys keys.txt] ROM`
exits 0 and writes out.ppm (Netpbm PPM of the 64x32 screen [from memory: P3/P6 header]); a
missing/invalid file gives a one-line error, exit 1, never a panic — try a bogus path.
M7: Navigation — Esc in a game returns to the list, Esc in the list quits; both leave the terminal
clean (see M2). Check by hand; no headless command specified in GOAL.md.
M8: Done means — CI runs build/tests/clippy/fmt on push and PR; pushing a `v*` tag builds the linux
x86_64 binary and publishes a GitHub Release with the CHANGELOG section as notes, tag matching the
Cargo.toml version; README documents install (Releases or `cargo install --path chip8-cli`), how to
play, and the key map.

Ground truth outside the code [known, REFERENCES.md]: chip8Archive programs.json (titles/keys/speed/
quirks), danm8ku.8o source (keys hex 5/7/8/9 = WASD), Timendus suite README + ibm-logo/corax+/flags
pictures, trapexit CHIP-8 doc. None are local; fetch them to compare a real frame against the expected one.
