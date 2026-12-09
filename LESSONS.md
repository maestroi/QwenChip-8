# LESSONS.md — playbook for the small model working in this repo (qwenchip-8)

CHIP-8 emulator in Rust: cargo workspace `chip8-core` (lib) + `chip8-cli` (bin), every Cargo.toml at 0.1.0; run 1 = git tag `run1-archive` (reference only).
State: scaffold + core state + load_rom done (M1 PASS); no emulation yet — check-milestones.sh shows M2..M9 FAIL until each milestone's code lands; expected, not a regression.

## Where things live
- GOAL.md = constraints + evidence rule; PLAN.md = increments (checkboxes); ACCEPTANCE.md = M1–M9; TOOLS.md = toolchain/commands; CHECKS.md = ground-truth checks; NOTES.md = per-increment evidence log (history stays there); INTERVENTIONS.md = outside-the-loop changes.
- verify.sh: build + test + clippy -D warnings + fmt --check; prints "verify: OK" when all pass.
- scripts/check-milestones.sh: one function per M1..M9, runs the real ACCEPTANCE.md commands; exit 1 on any FAIL.
- scripts/ci.sh: fresh `git clone` into mktemp → build + test + version check; called by .github/workflows/ci.yml.
- chip8-core/src/lib.rs: Quirks (wrap, shift_vf_reset, load_store_inc_i, jump_offset) + Emulator (memory [u8;4096], display [bool;64*32], pc=0x200, Default impls) + load_rom (≤3584 bytes, oversize rejected before copy); tests in chip8-core/tests/.
- chip8-cli/src/main.rs: bin, usage-only until increment 1.10 wires the ROM file into load_rom; integration tests in chip8-cli/tests/cli.rs.
- roms/: Timendus 1-chip8-logo…7-beep (GPL-3.0), br8kout.ch8 + danm8ku.ch8 (CC0), LICENSES.md; goldens go in roms/ref/ (git-ignored, not created yet).

## Commands that work
- `./verify.sh` → "verify: OK"; `cargo build|test|clippy --workspace`, `cargo fmt --all` (table in TOOLS.md).
- `./scripts/check-milestones.sh` → today: M1 PASS, M2..M9 FAIL (expected until emulation lands in 1.10).
- `bash scripts/ci.sh` → fresh-clone build/test/version check (roms/ is git-ignored → build/test only; ROM checks run locally).
- Toolchain: rustc/cargo 1.100.1, clippy 0.1.100, rustfmt 1.11.0; edition 2021, no rust-toolchain pin.

## Conventions
- Evidence rule (GOAL.md): paste real command output into NOTES.md before marking an increment done; a colour count alone is never proof.
- Before feature work, scripts/evidence.sh (M9) must run from verify.sh: save frame.ppm + evidence.txt into "$(git rev-parse --git-dir)/openloop-evidence/", ratchet evidence.min — raise it, never lower it.
- TDD: add the test first; bin-only crates are integration-tested via `env!("CARGO_BIN_EXE_chip8-cli")`, no lib target needed.
- Headless contract: `--frames N --screenshot out.ppm`; output is P6 PPM, 64x32, bright on black.
- Scripted input: `--input keys.txt`, lines `frame key press|release`, key = [redacted] digit 0-f (parser lands in increment 3.1a).
- Quirks defaults = original COSMAC VIP behaviour (wrap on, rest off); roms/5-quirks.ch8 (increment 2.12b) decides the final configuration.
- No unsafe, no external emulation crates; core std-only; 1 frame = OPS_PER_FRAME ops (start at 10).
- ROMs have no header (first bytes are opcodes); pc starts at 0x200; font written to 0x050..0x0A0.
- TUI: unicode half-blocks, 1234/QWER/ASDF/ZXCV keys, ~60 Hz, Esc exits cleanly, works over SSH.
- Versions stay 0.1.0 in every Cargo.toml until release (scripts/ci.sh enforces); CHANGELOG.md records releases.

## Mistakes / dead ends to avoid
- Never call a frame good from blank/colour count: a frame after scripted input must DIFFER from the frame before it; compare to roms/ref/ goldens and ratchet the match.
- Never commit *.ch8 (`git rm --cached` keeps them on disk); target/ and roms/ref/ are git-ignored.
- check-milestones.sh `nonblank` assumes the exact 13-byte header `P6\n64 32\n255\n`; the CLI must emit exactly that. M5/M7 liveness compares two runs with `cmp` and needs real frame counts when input files land (increment 3.x).
- No bash test harness (cargo tests only): verify bash scripts by running them and pasting the real output into NOTES.md.
- verify.sh runs clippy -D warnings: keep `impl Default` next to every `new()` (new_without_default), and run `cargo fmt --all` before verifying (rustfmt splits single-line assert!).