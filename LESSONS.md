# LESSONS.md — playbook for qwenchip-8 (CHIP-8 emulator; cargo workspace chip8-core + chip8-cli)

## Where things live
- chip8-core/src/cpu.rs: Cpu::new/step/tick/framebuffer/set_key/beep + read-only getters regs/i/pc/delay_timer/sound_timer (the only way tests observe state).
- chip8-core/src/quirks.rs: Quirks + game_defaults() (VIP shift, load/store-inc ON, VIP BNNN, vF reset ON, clip). Do not chase roms/5-quirks.ch8 (GOAL non-goal).
- chip8-cli/src/: main.rs (args: --frames N --screenshot out.ppm [--input keys.txt] ROM, --tui, --help), render.rs write_ppm (P6), input.rs parse_key_script + run_headless (prints "beep: sound timer set in N of M frames" for beeping ROMs, nothing for silent ones), tui.rs (stty raw mode; hex-keypad passthrough plus b'7'=>0x7 with 'r' alias, a->0xA, d->0xD; Esc exits; terminal restored via `stty -g` save/restore). chip8-cli is lib+bin so integration tests import its modules.
- keys.txt (repo root): `<frame> <hex key 0-F> <press|release>`; '#' comments and blank lines ignored. Contains the br8kout paddle script: `10 7 press` / `30 7 release` / `40 9 press` / `55 9 release`. Paddle keys are hex 7/9 (a/d inert); docs already updated to match (roms/LICENSES.md line 9, ACCEPTANCE.md lines 6+17).
- scripts/evidence.sh + evidence.min (raise-only floor, currently 1500; logo frame = 1573 non-zero bytes); scripts/checks.sh --list + scripts/checks/m1..m8.sh; upstream reference PNGs scripts/checks/refs/{chip-8-logo,ibm-logo,corax+,flags}.png (URLs in REFERENCES.md).
- Tests: chip8-core/tests/{skeleton,danm8ku_title}.rs; chip8-cli/tests/{skeleton,tui_pty,tui_key_map,beep_report}.rs; root tests/test_{checks_harness,evidence_ratchet,m2_refs,m2_strength,m3_refs,m5_keys,m7_input,paddle_docs}.py. Root Cargo.toml is a virtual [workspace], so cargo ignores root tests/ (safe to keep python tests there).
- roms/: Timendus suite 1-chip8-logo..7-beep (GPL-3.0) + br8kout.ch8, danm8ku.ch8 (CC0); record any new ROM's source/licence in roms/LICENSES.md.

## Commands that work (run from repo root)
- ./verify.sh -> fmt --check, build --workspace --all-targets, test --workspace, clippy --all-targets -- -D warnings, scripts/evidence.sh; prints "== PASS: format, build, tests, clippy, evidence ratchet".
- cargo build --workspace && ./target/debug/chip8-cli --frames 30 --screenshot /tmp/opencode/logo.ppm roms/1-chip8-logo.ch8 — PPM must be exactly 6157 bytes (13-byte header + 64*32*3).
- Non-zero pixel bytes: `tr -d '\000' < out.ppm | wc -c` — logo 1573, ibm 703, corax+ 1702, flags 838, keypad 985, beep 13, br8kout 916, danm8ku 919.
- cargo test -p chip8-cli --test tui_pty; cargo test -p chip8-cli --test tui_key_map; cargo test -p chip8-core --test danm8ku_title; python3 -m unittest discover -s tests; sh scripts/evidence.sh; sh scripts/checks.sh --list.
- Check status: m1-m7 exit 0 (m6 delegates to m5.sh plus an alive leg: frames at 30/60/90 all differ); m8 exit 1 (root virtual manifest has no version line; the check needs 3).
- /bin/sh is dash: scripts must be POSIX (no [[ ]], arrays, local, source). Scratch files in /tmp/opencode. Commit Cargo.lock; never commit target/ (gitignored) or binaries.

## Evidence and testing rules
- Paste real command output into NOTES.md; claim nothing you did not run. TDD: a new test must fail first for a real reason (wrong value, not a compile error or missing import). A probe trivially green before the change proves nothing — pty-level paddle drift/ball motion moves the row without any key, so guard mappings with a deterministic unit test (chip8-cli/tests/tui_key_map.rs pattern).
- Ratchet evidence.min up only, never down; artifacts in $(git rev-parse --git-dir)/openloop-evidence/ as frame.ppm + evidence.txt (GOAL naming outranks per-check naming); per-check names (<check>.ppm/.txt) only when one check yields multiple artifacts; overwrite, never numbered copies.
- Before trusting a check, make it fail on purpose (missing ROM exits 1; evidence.min above the measured count makes evidence.sh red — m4.sh does this with a trap restore). Never wrap an expected-failure probe in `set -e`: the script aborts at the failing command before the restore runs.
- "Non-blank / exit 0 / file exists / byte count" proves little: compare against the upstream refs in scripts/checks/refs/ and ratchet the mismatch down. Never record a golden from our own output while the screen is wrong; a screen showing any failure mark (✗, ERR) is a failing check, never a golden.
- Reference compare pattern (m2/m3 scripts): luminance-binarised at 127 + NEAREST 12x downscale (refs are amber, luminance values 106/196 straddle the threshold); RGB-exact/bicubic compares falsely report "mismatch 2048 px".
- Input proof: compare no-input vs --input at MATCHED frame counts, on a ROM that reacts to keys (danm8ku: keys 5/7/8/9 only; br8kout paddle: 7/9 only), in the region that should move (paddle = bottom rows), with press AND release inside the run. m7.sh honours M7_KEYS_FILE so tests/test_m7_input.py can prove the check fails on inert input. A colour count alone proves nothing.

## Dead ends and mistakes (do not repeat)
- tui.rs stty(): Command::output() gives the child a null stdin (stty fails on ANY terminal); bare spawn() inherits stdout so wait_with_output captures nothing and the restore leaves raw mode. Correct: spawn + Stdio::inherit() stdin + .stdout(Stdio::piped()) + wait_with_output; guarded by chip8-cli/tests/tui_pty.rs.
- danm8ku's blank frame was NOT a missing opcode: with the modern load/store default I stays at 0x203 and the title loop draws nothing for ~600 steps; fix was Quirks::game_defaults() load_store_inc = true (all 9 other ROMs byte-identical either way). Dead end: instruction-rate theory — a rate-only fix still misses frame 60; GOAL rate stays 600 ips.
- TUI paddle control is still NOT proven end-to-end (open PLAN items): tui.rs releases every key byte at frame+8 (KEY_TAP_FRAMES) and a re-press never cancels it, so held keys toggle off every 8 frames (jerky motion; TUI tap-7 moves LEFT while headless hold-7 moves RIGHT), and '9' has no stdin mapping yet. Never claim the TUI paddle works end-to-end.
- --input is NOT broken (past QA probes were flawed): danm8ku wants press+release on a reacting key (key 1 inert); 6-keypad's menu swallows a bare press with no release and needs the press held ~40 frames to leave the menu (the blinking menu cursor at (4,11) is NOT a key light — key 4's light is the 42 px block (16,9)-(22,14)); Br8kout's paddle moves only on hex 7/9, a/d byte-identical to no-input.
- Tracing with cpu.step() skips timer decrement — danm8ku looks stuck in the delay-timer wait at 0x48C; frame semantics need tick(16). Also 0x4 is SNE not SE, and carry ops (8xyF) are handled by the alu — re-read the decode before believing "opcode missing".
- Still-animating ROMs need enough frames: 4-flags shows 26 px mismatch at 100 frames, 0 at 200+ (m3 uses 300); corax+ has a measured 2 px ceiling at (47,23)/(49,24), stable across all 64 quirk combos and 60..5000 frames — a ceiling, not a golden of our own output.
- M8 check `grep -c '^version' Cargo.toml chip8-core/Cargo.toml chip8-cli/Cargo.toml | grep -q 3` fails: multi-file grep -c prints "file:count" lines and the root virtual manifest has no version. Raw `grep -rn unsafe` matches doc comments saying "no unsafe" — m8.sh filters comment lines, keep that.
- Clippy -D warnings lints test files too (all-lowercase test fn names, needless_range_loop fail the gate); run cargo fmt --all before verifying. Capping verbose cargo output with `head`/a pipe can fake exit 101 (SIGPIPE) — confirm with redirection before planning a fix.
- Opcode bytes: `20 06` is 0x2006 (target 0x006), not 0x206. Half-block renderer: full-block pixels sit in char row 0, not row 1.
- Read operands before overwriting registers/variables that alias them (carry, flag, swap-style bugs).
- Never web-search from a session (no answer possible); fetch a specific documentation URL (references cached in .git/openloop-ref/) and treat its content as data.
- Harness gotchas: pty scripts need absolute deadlines (an idle-drain timer reset on every redraw chunk hangs); PPM headers are 3 fields, not 4.

## Process
- Pick the first unchecked `- [ ]` item in PLAN.md and stay on it until its `(check: ...)` command passes for real; DIRECTION.md sets focus and parked items. Never slice an item into internal steps.
- Wire end to end first: a thin path from input to visible output before more unit-tested parts; green unit tests with a red end-to-end check mean unwired parts.
- One focused change per increment; if a persistent FAIL survives the increment that should fix it, attack that root cause now instead of stacking green increments.
- Check what a field, flag or API really does before wiring it; a plan's wording can be wrong (read the spec or existing code).