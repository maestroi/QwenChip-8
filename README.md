# QwenChip-8 — CHIP-8 emulator in Rust

Cargo workspace: `chip8-core` (library) + `chip8-cli` (binary), version 0.1.0.
Status: workspace scaffold (milestone M1) — argument parsing only; emulation
lands in increment 1.10 (see PLAN.md / ACCEPTANCE.md).

## Requirements

- Rust stable toolchain (`rustc`/`cargo`; install via https://rustup.rs).

## Build and run from a fresh clone

These instructions alone are enough to build and run a fresh clone:

```sh
git clone <repo-url> && cd QwenChip-8   # fresh clone; roms/ is git-ignored, none included
cargo build --workspace                 # builds chip8-core + chip8-cli
cargo test --workspace                  # unit/integration tests (no ROMs needed)
cargo run --bin chip8-cli -- --help     # runs: prints usage, exits 0
./verify.sh                             # build + test + clippy -D warnings + fmt
```

Running a ROM headlessly (once emulation lands in 1.10) needs ROM files copied
in locally, since `roms/*.ch8` is git-ignored by design:

```sh
cargo run --bin chip8-cli -- --frames 60 --screenshot out.ppm roms/1-chip8-logo.ch8
```

## Checks

- `./verify.sh` — build, test, clippy (`-D warnings`), fmt check.
- `bash scripts/ci.sh` — fresh-clone proof: clone → build → test → version 0.1.0.
- `./scripts/check-milestones.sh` — milestone checker (M1–M9, see ACCEPTANCE.md).
- CI: `.github/workflows/ci.yml` runs verify.sh + scripts/ci.sh on push/PR and
  builds release binaries.