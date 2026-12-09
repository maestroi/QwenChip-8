# LESSONS.md — playbook for the small model working in this repo (qwenchip-8)

CHIP-8 emulator, Rust workspace chip8-core (lib) + chip8-cli (bin), versions 0.1.0.
State (after 1.13): PASS M1/M2/M3/M6/M9; FAIL M4 (5-quirks blank), M5/M7×2 (no roms/inputs/*.txt), M8 (no TUI) — expected, not regressions.
Next: 1.14 tester run, then 2.x opcodes (Cxkk, 8xy4, skips pending), 3.1a scripted input, 5.1b TUI.

## Where things live
- Docs: GOAL.md (constraints+evidence rule), PLAN.md (increments), ACCEPTANCE.md (M1–M9), TOOLS.md (commands),
  CHECKS.md (ground-truth checks), NOTES.md (evidence log), DIRECTION.md, INTERVENTIONS.md.
- verify.sh = build+test+clippy -D warnings+fmt+evidence → "verify: OK"; scripts/check-milestones.sh =
  one function per M1..M9, exit 1 on any FAIL; scripts/ci.sh = fresh-clone build/test/version;
  scripts/evidence.sh ratchets evidence.min (writes .git/openloop-evidence/); golden compares ratchet goldens.min=100 (raise-only).
- chip8-core/src/lib.rs: Quirks (Default = COSMAC VIP: wrap on, rest off), Emulator (memory [u8;4096], display [bool;64*32], pc=0x200, Default),
  load_rom (≤3584B, oversize rejected pre-copy), clear_display, step (00E0/00EE/1NNN/2NNN/6xKK/7xKK/Annn/0xD; unknown ops ignored, never panic), run_frame, OPS_PER_FRAME=10;
  tests in chip8-core/tests/, one file per opcode family.
- chip8-cli/src/main.rs: arg parse + headless --frames/--screenshot → PPM; --tui (5.1b) and --input
  (3.1a) stubs exit 1; tests in chip8-cli/tests/. Goldens → roms/ref/, inputs → roms/inputs/ (git-ignored).

## Commands that work
- ./verify.sh → "verify: OK"; cargo build|test|clippy --workspace; cargo fmt --all before verifying.
- ./scripts/check-milestones.sh → M1/M2/M3/M6/M9 PASS, 5 FAIL (expected); bash scripts/ci.sh → fresh-clone OK.
- cargo run --bin chip8-cli -- --frames 60 --screenshot /tmp/out.ppm roms/1-chip8-logo.ch8 → exit 0, 6157-byte PPM;
  cmp -s roms/ref/1-chip8-logo.ppm /tmp/out.ppm; same pattern for roms/2-ibm-logo.ch8 vs roms/ref/2-ibm-logo.ppm (CHECKS.md golden-logo/golden-ibm).

## Conventions
- Evidence rule: paste real output into NOTES.md before marking an increment done; colour counts are
  never proof — compare frames to roms/ref/ goldens, ratchet goldens.min; a frame after scripted input must DIFFER.
- TDD: test first; bin-only crates are integration-tested via env!("CARGO_BIN_EXE_chip8-cli"), no lib target.
- Headless output: P6 PPM 64x32 bright-on-black, exact 13-byte header "P6\n64 32\n255\n" + 6144 RGB bytes.
- ROMs headerless; pc starts 0x200, +2 per instruction; font at 0x050..0x0A0; roms/5-quirks.ch8 (2.12b)
  decides final Quirks config. Scripted input (3.1a): --input keys.txt, lines "frame key press|release".
- No unsafe, no external emulation crates; core std-only; versions stay 0.1.0 until release (ci.sh enforces).

## Mistakes / dead ends to avoid
- PPM pixels are 3 RGB bytes: writing 1 byte/pixel (2061 B) fails nonblank; reading goldens at 1 byte/pixel renders "noise".
- 00EE ≠ 00E0: the 0x00E0 arm + match `_ => {}` ignored it — give 00EE its own arm.
- Never commit *.ch8 (git rm --cached keeps them on disk); target/ and roms/ref/ are git-ignored.
- Don't assert memory all-zero: fontset writes 0x050..0x0A0 (initial_state.rs excludes that region).
- M5/M7 liveness compares two runs with cmp; needs real frame counts once roms/inputs/ lands (3.x).
- No bash test harness: verify bash scripts by running them, paste output into NOTES.md.
- clippy -D warnings: impl Default next to every new(); one-arm match fires single_match (use if op == 0x00E0); rustfmt splits single-line asserts — cargo fmt --all before verify.