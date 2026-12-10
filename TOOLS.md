# TOOLS.md — toolchain, commands and gotchas for qwenchip-8

Investigated 2026-12-10 at commit bba8f6a (branch `openloop/2026-12-10-run3`).

## State of the repo

Fresh restart (run 3). Per GOAL.md the project **will be** a Rust cargo workspace:
`chip8-core` (library) + `chip8-cli` (binary), a CHIP-8 emulator. Right now there is
**no Rust code yet** — only GOAL.md, .gitignore, INTERVENTIONS.md, openloop.log and
the ROM fixtures in `roms/`. No Makefile, no CI config, no pre-commit hooks.

## Language and stack

- Language: Rust (target edition: 2021 or 2024 — rustc 1.100 supports both).
- Build system: Cargo (workspace root `Cargo.toml` with members `chip8-core`, `chip8-cli`).
- Test runner: `cargo test`.
- Lint: `cargo clippy` (component installed). Formatter: `cargo fmt` / rustfmt (installed).
- Constraints from GOAL.md: no `unsafe`, no external emulation crates; std-only for
  terminal/image output; quirks configurable; sound is just a flag.

## Installed tool versions (verified by running them)

| Tool | Version | Path |
|---|---|---|
| cargo | 1.100.1 (3acc79c0c 2026-11-05) | ~/.cargo/bin/cargo |
| rustc | 1.100.1 (20ddd0171 2026-11-25) | ~/.cargo/bin/rustc |
| rustfmt | 1.11.0-stable | ~/.cargo/bin/rustfmt |
| clippy | 0.1.100 (cargo-clippy) | ~/.cargo/bin/clippy-driver |
| git | 2.43.0 | system |
| /bin/sh | dash (POSIX only — no `[[`, no arrays, no `local`) | — |

No `rust-toolchain.toml`; the toolchain above is what `cargo` resolves to.

## Commands (once the workspace exists)

```sh
cargo build --workspace --all-targets        # build lib + bin + tests
cargo test --workspace                       # run all tests
cargo fmt --all -- --check                   # formatting check (lint, cheap)
cargo fmt --all                              # apply formatting
cargo clippy --workspace --all-targets -- -D warnings   # linter, warnings are errors
```

Run the emulator (once `chip8-cli` exists), from the workspace root:

```sh
target/debug/chip8-cli --frames N --screenshot out.ppm   # headless; what checks use
target/debug/chip8-cli --tui roms/danm8ku.ch8            # terminal play, Esc quits
target/debug/chip8-cli --input keys.txt roms/<game>.ch8  # scripted input
```

ROM fixtures (already in `roms/`, see `roms/LICENSES.md`): Timendus test suite
`1-chip8-logo.ch8` … `7-beep.ch8` (GPL-3.0) and games `br8kout.ch8`, `danm8ku.ch8` (CC0).

## verify.sh

`./verify.sh` (POSIX sh, `set -e`) is the repo gate. Behaviour:

- No `Cargo.toml` → prints the bootstrap note and exits **0** (nothing exists to break;
  this is the fresh-repo state).
- `Cargo.toml` present → runs build, tests, `cargo fmt --check`, `cargo clippy -D warnings`,
  and `scripts/evidence.sh` if that file exists (GOAL.md requires the evidence ratchet to be
  run from verify.sh). Any failure exits **non-zero** immediately.
- Missing cargo on PATH → exits non-zero with a clear message.

## Gotchas

- `.gitignore` did not list `target/`; added 2026-12-10 (bootstrap). Never commit `target/`
  or binaries — GOAL.md constraint. `Cargo.lock` should be committed once the workspace
  exists (it is a binary workspace).
- GOAL.md says roms are "git-ignored", but they are in fact **tracked** (commit f73b95c) and
  `.gitignore` does not ignore `roms/`. Treat the tracked fixtures as the source of truth;
  do not add new binary ROMs without recording source/licence in `roms/LICENSES.md`.
- First `cargo build` with real dependencies needs network to fetch crates; afterwards it is
  offline. Clippy re-checks everything, so keep `-D warnings` but expect a one-off cost.
- TUI mode needs a real terminal; all automated checks must use headless mode
  (`--frames N --screenshot`). Esc is the TUI quit key.
- Evidence rule (GOAL.md): a colour count or a blank frame proves nothing. The ratchet
  (`scripts/evidence.sh`, `evidence.min` under `$(git rev-parse --git-dir)/openloop-evidence/`)
  must only ever improve. verify.sh already hooks it in.
- Scripts must stay POSIX sh-compatible (`/bin/sh` is dash here).
