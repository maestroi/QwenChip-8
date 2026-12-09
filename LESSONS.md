# LESSONS.md — playbook for the small model working in this repo (qwenchip-8)

CHIP-8 emulator in Rust: workspace `chip8-core` (lib) + `chip8-cli` (bin), all Cargo.toml at 0.1.0.
State now: check-milestones M1/M6/M9 PASS, 9 FAIL lines M2–M5/M7–M8 — expected until draw (1.8), input
(3.x), TUI (5.x); not a regression. scripts/evidence.sh exists; evidence.min=0 until frames are non-blank.

## Where things live
- Docs: GOAL.md constraints+evidence rule; PLAN.md increments (next unchecked: 1.8 draw DxyN); ACCEPTANCE.md
  M1–M9; TOOLS.md commands; CHECKS.md ground-truth checks; NOTES.md evidence log; DIRECTION.md; INTERVENTIONS.md.
- verify.sh = build+test+clippy -D warnings+fmt --check+evidence → "verify: OK"; scripts/check-milestones.sh =
  one function per M1..M9 (exit 1 on any FAIL); scripts/ci.sh = fresh clone → build/test/version;
  scripts/evidence.sh = ratchet vs evidence.min (raise, never lower).
- chip8-core/src/lib.rs: Quirks (Default = COSMAC VIP: wrap on, rest off), Emulator (memory [u8;4096],
  display [bool;64*32], pc=0x200, Default impl), load_rom (≤3584B, oversize rejected before copy),
  clear_display, step (00E0/00EE/1NNN/2NNN; unknown ops ignored, never panic), run_frame, OPS_PER_FRAME=10;
  tests in chip8-core/tests/.
- chip8-cli/src/main.rs: arg parse + headless --frames/--screenshot → PPM; --tui (5.1b)/--input (3.1a)
  stubs exit 1; tests in chip8-cli/tests/. Goldens → roms/ref/, inputs → roms/inputs/ (git-ignored).

## Commands that work
- `./verify.sh` → "verify: OK"; `cargo build|test|clippy --workspace`; `cargo fmt --all` before verifying.
- `./scripts/check-milestones.sh` → M1/M6/M9 PASS, rest FAIL (expected); `bash scripts/ci.sh` → fresh-clone OK.
- `cargo run --bin chip8-cli -- --frames 60 --screenshot /tmp/out.ppm roms/1-chip8-logo.ch8` → exit 0, 6157-byte PPM (blank until 1.8).

## Conventions
- Evidence rule: paste real output into NOTES.md before marking an increment done; colour counts are never
  proof — compare frames to roms/ref/ goldens and ratchet the match; a frame after scripted input must DIFFER.
- TDD: test first; bin-only crates are integration-tested via `env!("CARGO_BIN_EXE_chip8-cli")`, no lib target.
- Headless output: P6 PPM 64x32 bright-on-black, exact 13-byte header `P6\n64 32\n255\n` + 6144 RGB bytes (1 byte/pixel = 2061 B fails nonblank).
- ROMs headerless; pc starts 0x200, +2 per instruction; font at 0x050..0x0A0; roms/5-quirks.ch8 (2.12b)
  decides the final Quirks config. Scripted input (3.1a): `--input keys.txt`, lines `frame key press|release`.
- No unsafe, no external emulation crates; core std-only; versions stay 0.1.0 until release (ci.sh enforces).

## Mistakes / dead ends to avoid
- 00EE ≠ 00E0: the `if op == 0x00E0` arm + match `_ => {}` ignored it (1.7 dead end) — give it its own `else if op == 0x00EE` arm.
- Never commit *.ch8 (`git rm --cached` keeps them on disk); target/ and roms/ref/ are git-ignored.
- Don't assert memory all-zero: fontset writes 0x050..0x0A0 (initial_state.rs excludes that region).
- M5/M7 liveness compares two runs with `cmp`; needs real frame counts once roms/inputs/ lands (3.x).
- No bash test harness (cargo tests only): verify bash scripts by running them, paste output into NOTES.md.
- clippy -D warnings: `impl Default` next to every `new()`; one-arm match fires single_match (use
  `if op == 0x00E0`); rustfmt splits single-line asserts — `cargo fmt --all` before verify.