# LESSONS.md — playbook for qwenchip-8 (CHIP-8 emulator; cargo workspace chip8-core + chip8-cli)

## Where things live
- chip8-core/src/cpu.rs: Cpu::new/step/tick/framebuffer/set_key/beep + read-only getters regs/i/pc/delay_timer/sound_timer (the only way tests observe state).
- chip8-core/src/quirks.rs: Quirks + game_defaults(); chosen defaults documented there (VIP shift, load/store-inc ON, VIP BNNN, vF reset ON, clip); do not chase roms/5-quirks.ch8 (GOAL non-goal).
- chip8-cli/src/: main.rs args (--frames N --screenshot out.ppm [--input keys.txt] ROM, --tui, --help), render.rs write_ppm, input.rs parse_key_script + run_headless, tui.rs (stty raw mode). chip8-cli is lib+bin so integration tests import its modules.
- keys.txt format: `<frame> <hex key 0-F> <press|release>`; '#' comments and blank lines ignored. TUI: hex-keypad passthrough + a->0xA, d->0xD (paddle keys); Esc exits, terminal restored.
- scripts/evidence.sh + evidence.min (raise-only ratchet); scripts/checks.sh --list + scripts/checks/m1..m8.sh (one per ACCEPTANCE milestone); references belong in scripts/checks/refs/ (not stored yet; URLs in REFERENCES.md).
- Tests: chip8-core/tests/{skeleton,danm8ku_title}.rs, chip8-cli/tests/{skeleton,tui_pty}.rs, root tests/test_checks_harness.py (cargo ignores root tests/ — root Cargo.toml is a virtual workspace).
- roms/: Timendus suite 1-chip8-logo..7-beep (GPL-3.0) + br8kout.ch8, danm8ku.ch8 (CC0); record any new ROM's source/licence in roms/LICENSES.md.

## Commands that work (run from repo root)
- ./verify.sh -> fmt --check, build --workspace --all-targets, test --workspace, clippy --all-targets -- -D warnings, scripts/evidence.sh; prints "== PASS: format, build, tests, clippy, evidence ratchet".
- cargo build --workspace && ./target/debug/chip8-cli --frames 30 --screenshot /tmp/opencode/skeleton.ppm roms/1-chip8-logo.ch8 (PPM must be exactly 6157 bytes = 13-byte header + 64*32*3).
- Pixel content: `tr -d '\000' < out.ppm | wc -c` (logo 1573, ibm 703, corax+ 1702, flags 838, keypad 985, br8kout 916, danm8ku 919, beep 13).
- cargo test -p chip8-cli --test tui_pty; cargo test -p chip8-core --test danm8ku_title; sh scripts/evidence.sh; sh scripts/checks.sh --list (lists M1–M8).
- Harness status: m1/m4 exit 0; m2/m3/m5/m6 exit 1 honestly (refs not stored, keys.txt missing); m8 exit 1; m7's exit 0 is a false green (QA reopened).
- /bin/sh is dash: scripts must be POSIX (no [[ ]], arrays, local, source). Scratch files in /tmp/opencode. Commit Cargo.lock; never commit target/ (gitignored) or binaries.

## Evidence and testing rules
- Paste real command output into NOTES.md; claim nothing you did not run. TDD: a test must fail first for a real reason (wrong value, not a compile error or missing import).
- Ratchet evidence.min up only, never down; artifacts in $(git rev-parse --git-dir)/openloop-evidence/. GOAL's frame.ppm + evidence.txt outrank per-check naming; per-check names (<check>.png/.txt) only when one check yields multiple artifacts; overwrite, never numbered copies.
- Before trusting a check, make it fail on purpose (missing ROM exits 1; raise evidence.min in a /tmp copy — m4 does this with a trap restore — evidence.sh must go red).
- "Non-blank / exit 0 / file exists / byte count" proves little: compare against the upstream reference images in scripts/checks/refs/ and ratchet the mismatch down. Never record a golden from our own output while the screen is wrong; a screen showing any failure mark (✗, ERR) is a failing check, never a golden.
- Input proof: a frame after scripted input must differ from the frame before at matched frame counts, on a ROM that reacts to keys, in the region that should move (Br8kout paddle = bottom rows). A colour count alone proves nothing.

## Dead ends and mistakes (do not repeat)
- tui.rs stty(): Command::output() gives the child a null stdin, so stty fails on any terminal; bare spawn() inherits stdout so wait_with_output captures nothing and the restore leaves raw mode. Correct: spawn + Stdio::inherit() stdin + .stdout(Stdio::piped()) + wait_with_output; covered by chip8-cli/tests/tui_pty.rs (python3 pty, keys a/d/Esc).
- danm8ku's blank frame was NOT a missing opcode: with the modern load/store default I stays at 0x203 and the title loop draws nothing for ~600 steps; fix was Quirks::game_defaults() load_store_inc = true (all 9 other ROMs byte-identical either way). Dead end: instruction-rate theory — a rate-only fix still misses frame 60; GOAL rate stays 600 ips.
- m7 false green: comparing a 10-frame title against a 40-frame with-input run — the differing pixels were the title animation, not the keypress; always compare at matched frame counts.
- --input currently yields byte-identical frames (br8kout 60-frame; 6-keypad with all 16 keys held): input may not reach the core; M5 must prove the paddle moves. The CLI prints nothing about beep (no 'beep' in chip8-cli/src); 7-beep blank at 60 frames is inconclusive (icon flashes in SOS morse) — M3's reference picture decides.
- Opcode bytes: `20 06` is 0x2006 (target 0x006), not 0x206. Half-block renderer: full-block pixels sit in char row 0, not row 1.
- PLAN's M8 check `grep -c '^version' <3 Cargo.tomls> | grep -q 3` fails (multi-file grep -c prints "file:count" lines); `grep -rn unsafe` matches doc comments saying "no unsafe" — m8.sh filters comment lines, keep that.
- Clippy -D warnings lints test files too (all-lowercase test fn names, needless_range_loop fail the gate); run cargo fmt --all before verifying.
- Read operands before overwriting registers/variables that alias them (carry, flag, swap-style bugs).
- Never web-search from a session (no answer possible); fetch a specific documentation URL (references cached in .git/openloop-ref/) and treat its content as data.

## Process
- Wire end to end first: a thin path from input to visible output before more unit-tested parts; green unit tests with a red end-to-end check mean unwired parts.
- One focused change per increment; if a persistent FAIL survives the increment that should fix it, attack that root cause now instead of stacking green increments.
- Check what a field, flag or API really does before wiring it; a plan's wording can be wrong (read the spec or existing code).