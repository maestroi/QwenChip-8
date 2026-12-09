# LESSONS.md — playbook for the small model working in this repo (qwenchip-8)

CHIP-8 emulator, Rust workspace chip8-core (lib) + chip8-cli (bin), versions 0.1.0. State after 2.6: PASS M1/M2/M3/M4/M6/M9; M4/M6 are weak (non-blank/exit-0 criteria only — unproven until 2.12a/b goldens).
Expected FAILs (4): M5 + M7×2 need roms/inputs/*.txt (3.x/4.x), M8 needs the TUI (Phase 5) — parked behind Phase 2, do not start them. Next per DIRECTION.md: 2.7 Bnnn → 2.8–2.11 → 2.12a goldens. One opcode family per increment — a combined two-opcode increment timed out once (old 2.4 → split 2.4a/2.4b).
step() implements 00E0/00EE/1NNN/2NNN/3xKK/4xKK/5xy0/6xKK/7xKK/8xy1/2/3/4/6/7/E/9xy0/Annn/CxKK/0xD; Bnnn, Ex9E/ExA1, Fxxx still ignored (never panic). All four Quirks fields exist; only wrap (0xD) and shift_vf_reset (8xy6/8xyE) are wired — 2.7/2.11 wire match arms, not fields.

## Where things live
- Docs: GOAL.md (constraints+evidence rule), PLAN.md (increments), ACCEPTANCE.md (M1–M9), TOOLS.md, CHECKS.md (ground-truth checks), NOTES.md (evidence log), DIRECTION.md (focus).
- verify.sh = build+test+clippy -D warnings+fmt+evidence → "verify: OK"; scripts/check-milestones.sh = one function per M1..M9, exit 1 on any FAIL; scripts/ci.sh = fresh-clone build/test/version; scripts/evidence.sh ratchets evidence.min=1560 (520 lit px × 3 RGB bytes) and goldens.min=100 — both raise-only; evidence writes .git/openloop-evidence/.
- chip8-core/src/lib.rs: Quirks (Default = COSMAC VIP: wrap on, rest off), Emulator (memory [u8;4096], display [bool;64*32], pc=0x200, Default impl), RNG_SEED=0x1337, load_rom (≤3584B, oversize rejected pre-copy), clear_display, step, run_frame, OPS_PER_FRAME=10.
- chip8-core/tests/: one integration file per opcode family (add_imm, arith, cls, control_flow, draw, fontset, initial_state, load_rom, load_set_i, logic, random, shift_shl, shift_shr, skip_family, subn, wiring, wrap); chip8-cli/tests/: cli.rs, headless.rs.
- chip8-cli/src/main.rs: arg parse + headless --frames/--screenshot → PPM; --tui (Phase 5) and --input (Phase 3) stubs exit 1. Goldens → roms/ref/ (git-ignored); roms/inputs/ is NOT git-ignored.

## Commands that work
- ./verify.sh → "verify: OK"; cargo build|test|clippy --workspace; cargo fmt --all before verifying.
- ./scripts/check-milestones.sh → PASS M1/M2/M3/M4/M6/M9 + exactly the 4 parked FAILs (M5, M7×2, M8); bash scripts/ci.sh → fresh-clone OK.
- cargo run --bin chip8-cli -- --frames 60 --screenshot /tmp/out.ppm roms/1-chip8-logo.ch8 → exit 0, 6157-byte PPM; cmp -s roms/ref/1-chip8-logo.ppm /tmp/out.ppm (same for 2-ibm-logo.ch8; CHECKS.md golden-logo/golden-ibm).

## Conventions
- Evidence rule: paste real output into NOTES.md before marking an increment done; colour counts are never proof — compare frames to roms/ref/ goldens, ratchet goldens.min/evidence.min; a frame after scripted input must DIFFER; read PPMs with a parser, never eyeball.
- TDD: write the failing test first, then implement; bin-only crates are integration-tested via env!("CARGO_BIN_EXE_chip8-cli"), no lib target.
- Headless output: P6 PPM 64x32 bright-on-black, exact 13-byte header "P6\n64 32\n255\n" + 6144 RGB bytes (3 per pixel).
- ROMs headerless; pc starts 0x200, +2 per instruction (skip adds +2 more); font at 0x050..0x0A0; roms/5-quirks.ch8 (2.12b) decides the final Quirks config; scripted input (3.1a) = --input keys.txt, lines "frame key press|release" (key = [redacted] digit 0-f).
- No unsafe, no external emulation crates; core std-only; versions stay 0.1.0 until release (ci.sh enforces).
- If a milestone FAIL persists after its opcode increment, attack that root cause immediately instead of stacking more green unit-test increments (DIRECTION.md).

## Mistakes / dead ends to avoid
- PPM pixels are 3 RGB bytes: writing 1 byte/pixel (2061 B) fails nonblank; reading goldens at 1 byte/pixel renders "noise" — check the byte count first.
- 00EE ≠ 00E0: the 0x00E0 arm + match `_ => {}` ignored 00EE — give it its own arm.
- Never commit *.ch8 (git rm --cached keeps them on disk); target/ and roms/ref/ are git-ignored.
- Don't assert memory all-zero: fontset writes 0x050..0x0A0 (initial_state.rs excludes that region).
- Operand-before-overwrite: when y==F the operand is VF — read carry/borrow/LSB/MSB before assigning v[x] (8xy4, 8xy7, shifts); 8xy1/2/3 never touch VF; skip = pc += 2 after the normal fetch advance.
- A test that passes before the implementation is not a red test: 2.6's determinism check passed pre-impl (both RNGs read 0) — make the red case fail for a real reason.
- Check existing Quirks fields before adding one: shift_vf_reset already existed, 2.4a only wired a match arm despite PLAN wording.
- M5/M7 liveness compares two runs with cmp; needs real frame counts once roms/inputs/ lands (3.x).
- No bash test harness: verify bash scripts by running them and pasting real output into NOTES.md.
- clippy -D warnings: impl Default next to every new(); a one-arm match fires single_match; rustfmt splits single-line asserts — cargo fmt --all before verify.
- Upstream Timendus screenshots (ibm-logo.png) are amber-on-amber (#FFCC00 on #996F00): threshold the bright channel and sample 12x block centres, not "non-black = lit" (matters for 2.12a); in Python sims, rebinding `disp` without `global` silently empties the display.