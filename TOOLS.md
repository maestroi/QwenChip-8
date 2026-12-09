# TOOLS.md

Repo state: **bootstrap** — only GOAL.md, .gitignore, openloop.log exist. No code yet.
GOAL.md defines the intended project: a CHIP-8 emulator in Rust, cargo workspace with
`chip8-core` (library) + `chip8-cli` (binary).

## Language / toolchain

- Rust, stable toolchain via rustup (`~/.cargo/bin`).
- Installed and verified: rustc 1.100.1, cargo 1.100.1, clippy 0.1.100, rustfmt 1.11.0.
- No `rust-toolchain.toml` pin; no `.cargo/config` present.

## Build / test / lint / run

| What | Command |
|------|---------|
| Build | `cargo build --workspace` |
| Test | `cargo test --workspace` (plain `#[test]`/libtest; no test framework deps) |
| Lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Format check | `cargo fmt --all --check` |
| Run (headless) | `cargo run --bin chip8-cli -- --frames N --screenshot out.ppm [rom]` |
| Run (terminal) | `cargo run --bin chip8-cli -- --tui roms/<game>.ch8` |
| Scripted input | `--input keys.txt` (frame number + key press/release) |

`verify.sh` runs all four check commands (build, test, clippy -D warnings, fmt --check).
It exits 0 with a note while `Cargo.toml` is absent (bootstrap state), then enforces
everything once the workspace exists.

## Gotchas

- **GOAL.md constraints:** no `unsafe`, no external emulation crates, no external
  dependencies for core logic; terminal/image output must be small std-only code.
- **ROMs are git-ignored:** test/game ROMs live in `roms/` and are never committed;
  record each ROM's source/licence in `roms/LICENSES.md`. A fresh clone has no ROMs,
  so ROM-based checks cannot run until ROMs are added locally.
- **Evidence rule (GOAL.md):** feature work must add `scripts/evidence.sh` with a
  ratchet file (`evidence.min`), run it from verify.sh, and paste real output into
  NOTES.md. Not wired up yet — bootstrap only.
- **Never commit build output** (`target/` etc. — keep .gitignore intact).
- Quirks must be configurable with the Timendus test-suite defaults.