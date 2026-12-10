# LESSONS.md — playbook for the small model working in this repo (qwenchip-8)

CHIP-8 emulator, Rust workspace chip8-core (lib) + chip8-cli (bin), versions 0.1.0. State (verified 2026-12-10, NOTES 2.12c-ii-b2 QA): ./scripts/check-milestones.sh PASS M1/M2/M3/M4/M6/M9, exit 1 with exactly the 4 parked FAILs; all 5 roms/ref/ goldens 100% match (goldens.min=100, evidence.min=1560). Parked: M5 needs roms/inputs/keypad.txt + golden; M7×2 need roms/inputs/{br8kout,danm8ku}.txt + goldens; M8 needs the TUI — parked behind 2.12c per DIRECTION.md, do not start or claim them.
Weak claims: M4's 5-quirks golden proves only the menu screen — the body cannot reach the result screen until 3.3 adds the per-frame dt/st decrement (quirks-body.txt's 1-frame press/release pair never leaves the menu; a long-hold diagnostic leaves the menu and hangs on the splash grid). M6 passes exit-0 only until 3.3/3.3a adds an assertion — never claim "M6 met". Never re-claim M4 quirks on the menu golden alone.
Next: 3.3 — decrement dt/st per frame in run_frame, TDD red first (NOTES ii-b2: the real prerequisite for the quirks body; ii-b3's key-append premise is moot), then 3.3a-i/ii. After 3.3, re-scope 2.12c-ii-b3: hold '1' over several frames so the menu samples it and hold a spare key through end-of-body (the body's tail is `v0 := key; waitKeyRelease; jump main` — with no key held the result screen flashes for <1 frame).

## Where things live
- Docs: GOAL.md (constraints + evidence rule), PLAN.md (increments), ACCEPTANCE.md (M1–M9), CHECKS.md (one bullet per runnable ground-truth check), NOTES.md (evidence log), DIRECTION.md (focus/parked/watch), TOOLS.md.
- verify.sh = build+test+clippy -D warnings+fmt+evidence → "verify: OK".
- scripts/check-milestones.sh = one function per M1..M9, exit 1 on any FAIL; golden() ratchets goldens.min=100; m4 uses SUITE_FRAMES=5000; m5/m7 demand roms/inputs/*.txt + goldens; nonblank() assumes the exact 13-byte PPM header.
- scripts/evidence.sh ratchets evidence.min=1560 (520 lit px × 3 RGB bytes), writes .git/openloop-evidence/; both ratchets raise-only. scripts/ci.sh = fresh-clone build/test + all packages at 0.1.0.
- chip8-core/src/lib.rs: Quirks (Default = COSMAC VIP: wrap on, shift_vf_reset/jump_offset/load_store_inc_i off), Emulator (memory [u8;4096], display [bool;64*32], pc=0x200, impl Default), RNG_SEED=0x1337 (xorshift32 13/17/5), load_rom (≤3584 B, oversize rejected pre-copy), clear_display, step, run_frame (steps OPS_PER_FRAME=10 times; dt/st NOT decremented — 3.3's job), parse_key_script + ScriptEvent.
- step() decodes 00E0/00EE/1NNN/2NNN/3xKK/4xKK/5xy0/6xKK/7xKK/8xy0-7/8xyE/9xy0/Annn/Bnnn/CxKK/DxyN/E99E/ExA1/FX07/FX0A/FX15/FX18/FX1E/FX29/FX33/FX55/FX65; unknown opcodes ignored, never panic. 8xy1=OR / 8xy2=AND. Quirks wired: wrap (0xD), shift_vf_reset (8xy6/8xyE), jump_offset (Bnnn: NNN+V0), load_store_inc_i (FX55/FX65).
- chip8-core/tests/: one integration file per opcode family (add_imm, arith, bnnn, cls, control_flow, draw, fontset, initial_state, key_skip, load_rom, load_set_i, logic, mem_fx1e, mem_fx29, mem_fx33, mem_fx55_fx65, mov_8xy0, quirks_config, random, scripted_input, shift_shl, shift_shr, skip_family, sub_8xy5, subn, timers, wiring, wrap); chip8-cli/tests/: cli.rs, headless.rs, scripted_input_cli.rs.
- chip8-cli/src/main.rs: arg parse; --frames/--screenshot → PPM; --input applies events with frame == f before frame f's instructions (0-based); --tui stub exits 1 (lands in 5.1b).
- roms/ref/ goldens (git-ignored): 1-chip8-logo, 2-ibm-logo, 3-corax+, 4-flags, 5-quirks .ppm. roms/inputs/ IS tracked: quirks.txt = "10 f press" (NEVER edit — the quirks-exit-menu check pins it at 936 bytes); quirks-body.txt = "10 1 press" + "11 1 release" (the 1-frame pair is never sampled by the menu; edit only after 3.3, with a long hold). *.ch8 stay on disk but git-ignored.

## Commands that work
- ./verify.sh → "verify: OK"; cargo build|test|clippy --workspace; run cargo fmt --all before verifying.
- ./scripts/check-milestones.sh → PASS M1/M2/M3/M4/M6/M9 + exactly the 4 parked FAILs (M5, M7×2, M8), exit 1; bash scripts/ci.sh → fresh-clone OK.
- cargo run --bin chip8-cli -- --frames 60 --screenshot /tmp/out.ppm roms/1-chip8-logo.ch8 → exit 0, 6157-byte PPM; cmp -s roms/ref/<name>.ppm /tmp/out.ppm per CHECKS.md golden bullet (corax+/flags/quirks use --frames 5000).
- Scripted input: cargo run -q --bin chip8-cli -- --frames 300 --screenshot /tmp/q.ppm --input roms/inputs/quirks.txt roms/5-quirks.ch8 → leaves the menu (CHECKS.md quirks-exit-menu; 312 lit px vs menu 316). Count lit px: tail -c +14 FILE | LC_ALL=C tr -d '\0' | wc -c (awk needs LC_ALL=C).
- Scratch diagnostics go in /tmp/opencode (never commit): printf '10 1 press\n4000 1 release\n' > /tmp/opencode/longhold.txt; cargo run -q --bin chip8-cli -- --frames 5000 --screenshot /tmp/opencode/x.ppm --input /tmp/opencode/longhold.txt roms/5-quirks.ch8 → leaves the menu (521 lit px, splash grid).

## Conventions
- Evidence rule: paste real output into NOTES.md before marking an increment done; colour counts are never proof — compare frames to roms/ref/ goldens, ratchet goldens.min/evidence.min; a frame after scripted input must DIFFER; read PPMs with a parser, never eyeball.
- TDD: write the failing test first, then implement; the red must fail for a real reason (vacuous reds seen: determinism tests where both RNGs read 0; Vx=0 FX1E). Bin-only crates are integration-tested via env!("CARGO_BIN_EXE_chip8-cli"), no lib target.
- Headless output: P6 PPM 64x32, exact 13-byte header "P6\n64 32\n255\n" + 6144 RGB bytes (3 per pixel) = 6157 B total; 1 byte/pixel (2061 B) fails nonblank, and reading goldens at 1 byte/pixel renders "noise" — check the byte count first.
- ROMs headerless; pc starts 0x200, +2 per instruction (skip adds +2 more); font at 0x050..0x0A0.
- Quirk config decided: defaults stand, no flips — the only observable flip (shift_vf_reset) is pinned off by the 4-flags golden; chip8-core/tests/quirks_config.rs pins the menu quirk-independent. Provisional until the body run (blocked behind 3.3).
- Scripted input format: lines "frame key press|release", key = [redacted] digit 0-f ("10" rejected, "f" ok), blank lines skipped, line-numbered errors; events apply before that 0-based frame's instructions, so a release must be on a LATER frame than its press.
- 5-quirks ROM: headless renders the MENU (quirks-platform.png), not the result screen; keys E=cursor up, F=cursor down, A=select, 1-3=direct jump; every move/select ends in waitKeyRelease, so scripts need press+release pairs — a press-only script hangs ("10 f press" erases the cursor, 312 px). The menu's Ex9E checks run once per outer-loop iteration (spans several frames), so a 1-frame press window is never sampled — hold keys over many frames (long-hold f10→f4000 leaves the menu, 521 lit px, hangs on the splash grid).
- No unsafe, no external emulation crates; core std-only; versions stay 0.1.0 until release (ci.sh enforces).
- Keep increments tiny: one opcode family / one test file / one file + one run per increment (the unsplit 2.12c-ii/ii-b died on context limits — ii-b aborted past the 100k context cap).
- If a milestone FAIL persists after its opcode increment, attack that root cause immediately instead of stacking green unit-test increments (DIRECTION.md; golden runs caught a swapped 8xy1/8xy2 and missing 8xy0/8xy5 this way).

## Mistakes / dead ends to avoid
- Too-large increments die ("session failed or timed out", context-cap aborts) — never web search (Cowgod semantics + the nibble-arm patterns in lib.rs suffice) and split anything touching more than one opcode family.
- Check NOTES.md before re-running a recorded probe — repeats burn context (PLAN says do NOT repeat: single-key sweep NOTES 3.1b, 16-quirk-mask probe 2.12b, ii-a's 312-px menu-exit run, ii-b2's 5000-frame menu run).
- Don't work around the timer blocker with key scripts (ii-b3's append-a-pair premise is moot): the emulator never decrements dt/st (grep chip8-core/src chip8-cli/src: dt only in the FX07 read + FX15 write), so get-frames-per-second-chip8 spins on delay := 180 forever — do 3.3 first.
- 00EE ≠ 00E0: the 0x00E0 arm + match `_ => {}` silently ignored 00EE — give it its own arm.
- Don't assert memory all-zero: fontset writes 0x050..0x0A0 (initial_state.rs excludes that region) — pick test addresses clear of it (0x0300/0x0600).
- Operand-before-overwrite: when x or y == F the operand is VF — read carry/borrow/LSB/MSB before assigning v[x] (8xy4, 8xy5, 8xy7, shifts); 8xy1/2/3 never touch VF.
- Key ops read the key number from Vx (masked &0xF), not the register index.
- Check existing Quirks fields and their real semantics before wiring: jump_offset is NNN+V0 (SCHIP), not PC+kk; the FX55/FX65 field is load_store_inc_i (PLAN calls it "increment_i").
- Verify expected bytes against the code, not memory: this fontset's '2' glyph is [F0,10,F0,80,F0]; opcode encoding traps — 8xy0's low nibble must be 0 (0x8750, not 0x8705), 8F00 is x=F,y=0 (8FF0 is x=F,y=F).
- Timendus screens draw codes from embedded 4x4 sprites, NOT the fontset — an unreadable PPM grid is not automatically a font bug; diff against the suite's reference PNGs first (amber-on-amber #FFCC00 on #996F00: threshold the bright channel, sample 12x block centres, never "non-black = lit").
- DxyN XORs: a "redraw" loop toggles the glyph each cycle and the final frame depends on draw parity — draw once, then self-jump (120A).
- Python sims: rebinding `disp` without `global` silently empties the display; a /tmp PPM decoder once emitted unrelated Z80-disassembly lines (environment artifact) — treat such output as untrusted noise and rewrite the decoder minimal.
- No bash test harness: verify bash scripts by running them and pasting real output into NOTES.md.
- clippy -D warnings: impl Default next to every new(); a one-arm match fires single_match; rustfmt splits single-line asserts — cargo fmt --all before verify.