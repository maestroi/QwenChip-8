# LESSONS.md — playbook for the small model working in this repo (qwenchip-8)

CHIP-8 emulator in Rust: cargo workspace `chip8-core` (lib) + `chip8-cli` (bin).
Repo state: bootstrap — no Cargo.toml, no code yet; roms/ present. Run 1 = git tag `run1-archive` (reference only).

## Where things live
- GOAL.md = constraints + evidence rule; PLAN.md = increments; ACCEPTANCE.md = M1–M9;
  TOOLS.md = toolchain/commands; CHECKS.md = ground-truth checks; NOTES.md = evidence log.
- scripts/check-milestones.sh: one function per M1..M9, runs the real ACCEPTANCE.md commands.
- verify.sh: build/test/clippy/fmt; exits 0 with a note while Cargo.toml is absent.
- roms/: Timendus 1-chip8-logo…7-beep (GPL-3.0), br8kout.ch8 + danm8ku.ch8 (CC0), LICENSES.md.
- Goldens will live in roms/ref/ (git-ignored; directory does not exist yet).

## Commands that work today
- `./verify.sh` → "no Cargo.toml yet - bootstrap state", exit 0.
- `./scripts/check-milestones.sh` → 9 FAIL lines + exit 1; expected until code exists.
- Toolchain: rustc/cargo 1.100.1, clippy 0.1.100, rustfmt 1.11.0; edition 2021, no rust-toolchain pin.
- Once Cargo.toml exists: `cargo build|test|clippy|fmt --workspace` (table in TOOLS.md).

## Conventions
- Evidence rule: paste real command output into NOTES.md before marking an increment done; a colour count alone is never proof.
- Headless contract: `--frames N --screenshot out.ppm`; output is P6 PPM, 64x32, bright on black.
- Scripted input: `--input keys.txt`, lines `frame key press|release`, key = [redacted] digit 0-f.
- Quirks (shift, inc I, jump offset, VF reset, wrap) configurable with Timendus defaults; roms/5-quirks.ch8 decides the configuration.
- No unsafe, no external emulation crates; core std-only; 1 frame = OPS_PER_FRAME ops (start at 10).
- ROMs have no header (first bytes are opcodes); pc starts at 0x200; font written to 0x050..0x0A0.
- TUI: unicode half-blocks, 1234/QWER/ASDF/ZXCV keys, ~60 Hz, Esc exits cleanly, works over SSH.

## Mistakes / dead ends to avoid
- All-FAIL from check-milestones.sh in bootstrap state is the expected ground truth, not a regression; judge FAILs only once the milestone should pass.
- check-milestones.sh `nonblank` assumes the exact 13-byte header `P6\n64 32\n255\n`; the CLI must emit exactly that or golden checks break.
- Never call a frame good from blank/colour count: a frame after scripted input must DIFFER from the frame before it; compare to roms/ref/ goldens and ratchet the match.
- roms/*.ch8 are currently git-TRACKED and .gitignore has no `target/` or `roms/` entries: do not `git add .` until PLAN 0.2 fixes roms/ and target/ is ignored; never commit *.ch8.
- No bash test harness (cargo tests only): verify bash scripts by running them and pasting the real output into NOTES.md, as increment 0.1 did.