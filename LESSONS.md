# LESSONS.md — playbook for the small model working in this repo (qwenchip-8)

CHIP-8 emulator in Rust: cargo workspace `chip8-core` (lib) + `chip8-cli` (bin); run 1 = git tag `run1-archive` (reference only).
State: workspace scaffolded (M1 PASS); no emulation yet, so M2..M9 FAIL until increment 1.10.

## Where things live
- GOAL.md = constraints + evidence rule; PLAN.md = increments; ACCEPTANCE.md = M1–M9; TOOLS.md = toolchain/commands; CHECKS.md = ground-truth checks; NOTES.md = evidence log.
- scripts/check-milestones.sh: one function per M1..M9, runs the real ACCEPTANCE.md commands.
- verify.sh: cargo build/test/clippy -D warnings/fmt --check; prints "verify: OK" when all pass.
- chip8-cli/src/main.rs (bin, usage-only so far), chip8-cli/tests/cli.rs (integration tests), chip8-core/src/lib.rs (empty lib so far).
- roms/: Timendus 1-chip8-logo…7-beep (GPL-3.0), br8kout.ch8 + danm8ku.ch8 (CC0), LICENSES.md; goldens go in roms/ref/ (git-ignored, not created yet).

## Commands that work
- `./verify.sh` → "verify: OK" (build + test + clippy + fmt).
- `cargo build|test|clippy --workspace` and `cargo fmt --all` (table in TOOLS.md).
- `./scripts/check-milestones.sh` → exit 1 on any FAIL; today: M1 PASS, M2..M9 FAIL.
- Toolchain: rustc/cargo 1.100.1, clippy 0.1.100, rustfmt 1.11.0; edition 2021, no rust-toolchain pin.

## Conventions
- Evidence rule: paste real command output into NOTES.md before marking an increment done; a colour count alone is never proof.
- TDD: add the test first (chip8-cli/tests/cli.rs predates the scaffold); bin-only crates are integration-tested via `env!("CARGO_BIN_EXE_chip8-cli")`, no lib target needed.
- Headless contract: `--frames N --screenshot out.ppm`; output is P6 PPM, 64x32, bright on black.
- Scripted input: `--input keys.txt`, lines `frame key press|release`, key = [redacted] digit 0-f.
- Quirks (shift, inc I, jump offset, VF reset, wrap) configurable with Timendus defaults; roms/5-quirks.ch8 decides the configuration.
- No unsafe, no external emulation crates; core std-only; 1 frame = OPS_PER_FRAME ops (start at 10).
- ROMs have no header (first bytes are opcodes); pc starts at 0x200; font written to 0x050..0x0A0.
- TUI: unicode half-blocks, 1234/QWER/ASDF/ZXCV keys, ~60 Hz, Esc exits cleanly, works over SSH.

## Mistakes / dead ends to avoid
- M2..M9 FAIL from check-milestones.sh is expected until the milestone's code lands; not a regression.
- check-milestones.sh `nonblank` assumes the exact 13-byte header `P6\n64 32\n255\n`; the CLI must emit exactly that. M5/M7 liveness compares two runs with `cmp` and needs real frame counts when input files land (increment 3.x).
- Never call a frame good from blank/colour count: a frame after scripted input must DIFFER from the frame before it; compare to roms/ref/ goldens and ratchet the match.
- Never commit *.ch8 (`git rm --cached` keeps them on disk); target/ and roms/ref/ are git-ignored.
- No bash test harness (cargo tests only): verify bash scripts by running them and pasting the real output into NOTES.md.
- rustfmt rejects single-line assert! in tests — run `cargo fmt --all` before `./verify.sh`.