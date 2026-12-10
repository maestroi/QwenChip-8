# TOOLS.md — language, build, test, lint, run

State of the repo as of 2026-12-10: **fresh start**. Only `GOAL.md`, `.gitignore`,
`roms/` (with `LICENSES.md`) and bookkeeping files are committed. There is **no code yet**:
no `Cargo.toml`, no `src/`, no `scripts/`. Everything below describes the stack `GOAL.md`
mandates and the toolchain actually installed in this environment (versions verified by
running them).

## Language and stack (from GOAL.md)

- **Language:** Rust, `no_std`-free but **std-only is the constraint**: "No unsafe, no
  external emulation crates; terminal and image output may use small std-only code."
  Prefer zero external dependencies.
- **Build system:** Cargo **workspace** with two members:
  - `chip8-core` — library crate (the emulator core: CPU, timers, quirks, keyboard state).
  - `chip8-cli` — binary crate `chip8-cli` (terminal/TUI rendering, headless frame mode).
- **Emulator facts the code must honor:** 64x32 screen, ~60 Hz timers, ~500–700
  instructions/second, configurable quirks (shift, load/store increment, jump-with-offset,
  vF reset, wrap/clip) with defaults that make the ROMs in `roms/` play correctly.
  Non-goals: cycle accuracy, quirks test ROM pass, sound output (track the beep flag only),
  SUPER-CHIP/XO-CHIP, GUI window, debugger UI.

## Toolchain (verified in this environment)

| Tool | Version | Notes |
|---|---|---|
| rustup | installed, home `~/.rustup` | default toolchain: `stable-x86_64-unknown-linux-gnu`, target `x86_64-unknown-linux-gnu` |
| rustc | 1.100.1 | edition 2021 or 2024 both supported |
| cargo | 1.100.1 | workspace build/test |
| cargo clippy | 0.1.100 | lint; used with `-D warnings` in verify.sh |
| cargo fmt / rustfmt | 1.11.0 | format check in verify.sh |

Shims live in `~/.cargo/bin` (via rustup). In non-interactive shells that PATH may be
missing — `verify.sh` prepends `$HOME/.cargo/bin` if `cargo` is not found.

## Commands

All run from the repo root. Until `Cargo.toml` exists these fail; `verify.sh` reports
that state explicitly instead.

```sh
cargo build --workspace                          # build both crates
cargo test --workspace                           # tests (unit + integration in tests/)
cargo clippy --workspace --all-targets -- -D warnings   # lint (cheap; part of verify.sh)
cargo fmt --all -- --check                       # format check (cheap; part of verify.sh)
```

- **Test runner:** stock `cargo test`. No external harness. Unit tests in each crate,
  integration tests under `tests/`.
- **Linter:** `cargo clippy` (component installed). **Formatter:** `cargo fmt`
  (component installed). Both cheap enough to gate on; verify.sh fails on violations.

## How to run the program (once it exists)

Interactive (needs a terminal, works over SSH — that is the success criterion):

```sh
cargo run -p chip8-cli -- --tui roms/br8kout.ch8     # Esc exits cleanly, restores terminal
cargo run -p chip8-cli -- --tui roms/danm8ku.ch8
```

Headless (no terminal; this is what CI/verify uses, per GOAL.md success criterion 3):

```sh
chip8-cli --frames N --screenshot out.ppm [--input keys.txt] ROM
# keys.txt: frame number + key press/release; exits 0 and writes the frame
```

`keys.txt` format is defined by GOAL.md ("frame number + key press/release"); the exact
syntax is up to the implementation and must be documented when created.

## Fixtures: roms/

- `1-chip8-logo.ch8` … `7-beep.ch8` — Timendus test suite (GPL-3.0, unmodified fixtures;
  not linked into the emulator). Required to pass: IBM logo (2), corax+ (3), flags (4).
  `5-quirks.ch8` is a **non-goal** — do not chase it.
- `br8kout.ch8`, `danm8ku.ch8` — the two games that must play (CC0).
- Licences: see `roms/LICENSES.md`. Only freely licensed ROMs allowed.

## Evidence ratchet (GOAL.md, most important rule)

Nothing counts as working until real command output is shown. GOAL.md requires
`scripts/evidence.sh`, run from `verify.sh`, which runs the program on known input, saves
`frame.ppm` + `evidence.txt` into `$(git rev-parse --git-dir)/openloop-evidence/`, and
fails when the result is worse than the number in `evidence.min` (ratchet: raise, never
lower). A frame after scripted input must differ from the frame before it (proves the
program is alive). `verify.sh` runs `scripts/evidence.sh` automatically once it exists.

## Gotchas

- **No `Cargo.toml` yet.** `verify.sh` exits non-zero with an explicit message until the
  workspace is bootstrapped. That is the honest state, not a bug.
- **`.gitignore` does not ignore `target/`** (nor `*.ppm`/`out.ppm`). GOAL.md forbids
  committing build output or binaries, so add `target/` (and screenshot outputs) to
  `.gitignore` before the first `cargo build`, or `git status` will be polluted.
- **Do not add external emulation crates**; std-only terminal/image code is allowed.
- **No unsafe** (GOAL.md constraint) — consider a `#![deny(unsafe_code)]` in the crates.
- **Timers:** ~60 Hz, ~500–700 IPS — headless `--frames N` mode needs a deterministic
  frame/tick model so scripted input is reproducible.
- **Br8kout paddle keys (measured headless 2026-12-10): key 7 = paddle LEFT,
  key 9 = RIGHT** (~1px/frame, wraps edges; hex A/D do nothing in this ROM —
  `roms/LICENSES.md`'s "paddle: A and D" describes the keyboard, not the ROM).
  The TUI maps 'a'→7 / 'd'→9, so 'a' moves the paddle left — needed for the
  headless "paddle moved" evidence check.
- **Quirks defaults must be chosen and documented** (GOAL.md constraint); the quirks
  test ROM failing is expected and acceptable.
- Git: branch `openloop/2026-12-10-h2h`, remote `origin`; prior runs archived as tags
  (`run2-archive`, `run3a-archive`).

## Verify

```sh
./verify.sh    # toolchain check -> fmt -> build -> test -> clippy -> evidence ratchet
```

Exits 0 only when everything passes; non-zero on any failure (including "not
bootstrapped yet").