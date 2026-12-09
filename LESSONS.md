# LESSONS.md — playbook for the small model working in this repo (qwenchip-8)

CHIP-8 emulator, Rust workspace chip8-core (lib) + chip8-cli (bin), versions 0.1.0.
State (after 1.15): PASS M1/M2/M3/M6/M9; M4 corax+/flags and M6 PASS on weak criteria only (non-blank / exit 0, FX15 unimplemented) — not acceptance proof.
FAIL expected until Phase 2 lands: M4 5-quirks blank; M5/M7×2 no roms/inputs/*.txt; M8 no TUI.
Next (DIRECTION.md): Phase 2 opcodes 2.1→2.11 in order, then 2.12a/b; Phases 3-5 parked behind Phase 2 — no TUI until M4/M5 green.
Already in step(): 6xKK/7xKK/Annn — so 2.2 only needs 8xy4 and 2.6 only needs Cxkk (xorshift, masked with kk, deterministic seed).

## Where things live
- Docs: GOAL.md (constraints+evidence rule), PLAN.md (increments), ACCEPTANCE.md (M1–M9), TOOLS.md (commands), CHECKS.md (ground-truth checks), NOTES.md (evidence log), DIRECTION.md (focus).
- verify.sh = build+test+clippy -D warnings+fmt+evidence → "verify: OK"; scripts/check-milestones.sh = one function per M1..M9, exit 1 on any FAIL; scripts/ci.sh = fresh-clone build/test/version.
- scripts/evidence.sh ratchets evidence.min=1560 (520 lit px × 3 RGB bytes, raise-only, writes .git/openloop-evidence/); golden compares ratchet goldens.min=100 (raise-only).
- chip8-core/src/lib.rs: Quirks (Default = COSMAC VIP: wrap on, rest off), Emulator (memory [u8;4096], display [bool;64*32], pc=0x200, Default), load_rom (≤3584B, oversize rejected pre-copy), clear_display, step (00E0/00EE/1NNN/2NNN/6xKK/7xKK/Annn/0xD; unknown ops ignored, never panic), run_frame, OPS_PER_FRAME=10.
- chip8-core/tests/ + chip8-cli/tests/: one integration test file per opcode family (add_imm.rs, draw.rs, wrap.rs, ...; cli.rs, headless.rs).
- chip8-cli/src/main.rs: arg parse + headless --frames/--screenshot → PPM; --tui (5.1b) and --input (3.1a) stubs exit 1. Goldens → roms/ref/ (git-ignored); roms/inputs/ is NOT git-ignored.

## Commands that work
- ./verify.sh → "verify: OK"; cargo build|test|clippy --workspace; run cargo fmt --all before verifying.
- ./scripts/check-milestones.sh → M1/M2/M3/M6/M9 PASS + 5 expected FAILs; bash scripts/ci.sh → fresh-clone OK.
- cargo run --bin chip8-cli -- --frames 60 --screenshot /tmp/out.ppm roms/1-chip8-logo.ch8 → exit 0, 6157-byte PPM; cmp -s roms/ref/1-chip8-logo.ppm /tmp/out.ppm (same for 2-ibm-logo.ch8; CHECKS.md golden-logo/golden-ibm).

## Conventions
- Evidence rule: paste real output into NOTES.md before marking an increment done; colour counts are never proof — compare frames to roms/ref/ goldens, ratchet goldens.min/evidence.min; a frame after scripted input must DIFFER.
- TDD: write the failing test first, then implement; bin-only crates are integration-tested via env!("CARGO_BIN_EXE_chip8-cli"), no lib target.
- Headless output: P6 PPM 64x32 bright-on-black, exact 13-byte header "P6\n64 32\n255\n" + 6144 RGB bytes (3 per pixel).
- ROMs headerless; pc starts 0x200, +2 per instruction; font at 0x050..0x0A0; roms/5-quirks.ch8 (2.12b) decides the final Quirks config; scripted input (3.1a) = --input keys.txt, lines "frame key press|release" (key = [redacted] 0-f).
- No unsafe, no external emulation crates; core std-only; versions stay 0.1.0 until release (ci.sh enforces).
- If a milestone FAIL persists after its opcode increment, attack that root cause immediately instead of stacking more green unit-test increments (DIRECTION.md).

## Mistakes / dead ends to avoid
- PPM pixels are 3 RGB bytes: writing 1 byte/pixel (2061 B) fails nonblank; reading goldens at 1 byte/pixel renders "noise".
- 00EE ≠ 00E0: the 0x00E0 arm + match `_ => {}` ignored 00EE — give it its own arm.
- Never commit *.ch8 (git rm --cached keeps them on disk); target/ and roms/ref/ are git-ignored.
- Don't assert memory all-zero: fontset writes 0x050..0x0A0 (initial_state.rs excludes that region).
- M5/M7 liveness compares two runs with cmp; needs real frame counts once roms/inputs/ lands (3.x).
- No bash test harness: verify bash scripts by running them and pasting real output into NOTES.md.
- clippy -D warnings: impl Default next to every new(); a one-arm match fires single_match (use `if op == 0x00E0`); rustfmt splits single-line asserts — cargo fmt --all before verify.
- Upstream Timendus screenshots (ibm-logo.png) are amber-on-amber (#FFCC00 on #996F00): threshold the bright channel and sample 12x block centres, not "non-black = lit".