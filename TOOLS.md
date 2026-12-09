# TOOLS.md

Repo state: **bootstrap (run 2)** — GOAL.md, .gitignore, INTERVENTIONS.md, openloop.log
and `roms/` (test suite + games, with LICENSES.md). No code yet.
GOAL.md defines the intended project: a CHIP-8 emulator in Rust, cargo workspace with
`chip8-core` (library) + `chip8-cli` (binary). Run 1's version of this workspace is
kept as git tag `run1-archive` for reference.

## Language / toolchain

- Rust, stable toolchain via rustup (`~/.cargo/bin`).
- Installed and verified (2026-12-09): rustc 1.100.1, cargo 1.100.1,
  clippy 0.1.100, rustfmt 1.11.0.
- No `rust-toolchain.toml` pin; no `.cargo/config`; edition 2021 (run1 convention).

## Build / test / lint / run

| What | Command |
|------|---------|
| Build | `cargo build --workspace` |
| Test | `cargo test --workspace` (plain `#[test]`/libtest; no test-framework deps) |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Format check | `cargo fmt --all --check` |
| Run (headless) | `cargo run --bin chip8-cli -- --frames N --screenshot out.ppm roms/<rom>.ch8` |
| Run (terminal) | `cargo run --bin chip8-cli -- --tui roms/<game>.ch8` |
| Scripted input | `--input keys.txt` (frame number + key press/release) |

`verify.sh` runs build, test, clippy (`-D warnings`) and fmt check, plus
`scripts/evidence.sh` once that exists (GOAL.md evidence rule). While `Cargo.toml`
is absent (bootstrap state) it exits 0 with a note, then enforces everything.

## Gotchas

- **GOAL.md constraints:** no `unsafe`, no external emulation crates; core logic
  std-only; terminal/image output may use small std-only code.
- **Quirks configurable** (shift, load/store increment, jump-with-offset, vF reset,
  wrap/clip) with the Timendus test-suite defaults; `5-quirks.ch8` decides.
- **ROMs:** present in `roms/` (Timendus suite GPL-3.0; Br8kout/Danm8ku CC0, see
  `roms/LICENSES.md`). Never commit build output; keep `.gitignore` (incl. `target`)
  intact.
- **Evidence rule:** feature work must add `scripts/evidence.sh` (ratchet file
  `evidence.min`, frame.ppm + evidence.txt under `$(git rev-parse --git-dir)/openloop-evidence/`)
  and paste real output into NOTES.md. Not wired up yet — bootstrap only.
- **Headless is the contract:** checks use `--frames N --screenshot`, never a window;
  a blank frame or colour count alone is never proof (compare against reference/golden).