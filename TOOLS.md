# TOOLS.md — toolchain, commands and gotchas for qwenchip-8

Investigated 2026-12-11 on branch `openloop/2026-12-11-goal` (commit `9286027`).
Every version in the table below was produced by actually running the tool in
this workspace, not copied from a note.

## State of the repo (read this first)

This is a **fresh bootstrap state**. Per `GOAL.md` the project **will be** a Rust
cargo workspace — `chip8-core` (library) + `chip8-cli` (binary) — a CHIP-8
emulator that plays `roms/br8kout.ch8` and `roms/danm8ku.ch8` in a terminal
(headless checks + TUI over SSH).

Right now there is **no Rust code yet**. The only tracked files are:

```
.gitignore
GOAL.md
roms/1-chip8-logo.ch8 … roms/7-beep.ch8   (Timendus test suite, GPL-3.0)
roms/br8kout.ch8, roms/danm8ku.ch8        (games, CC0)
roms/LICENSES.md
```

There is **no `Cargo.toml`, no `src/`, no tests, no scripts/**. `target/` holds
stale artifacts from earlier aborted runs but is untracked (see gotchas — it is
*not* gitignored). Prior work lines exist on other branches
(`openloop/2026-12-09*`, `-2026-12-10-h2h`, `-2026-12-10-run3`, remote
`origin/openloop/2026-12-11-ms`) and show the intended layout (root
`Cargo.toml` with `members = ["chip8-core", "chip8-cli"]`, `resolver = "2"`,
edition 2021, zero dependencies), but this branch starts clean.

So: the build system, test runner and linter are all **Cargo-based and not yet
materialised**. `verify.sh` is written to run them the moment `Cargo.toml`
exists, and fails closed (see below) until then.

## Language and stack

- **Language:** Rust. Target edition **2021** (used by the prior branches'
  `Cargo.toml`; rustc 1.100 also supports 2024). No `rust-toolchain.toml`, so
  the installed stable toolchain below is what `cargo` resolves to
  (`rustup show`: `stable-x86_64-unknown-linux-gnu`, active/default).
- **Build system:** Cargo workspace. Root `Cargo.toml` with
  `members = ["chip8-core", "chip8-cli"]`, `resolver = "2"`.
- **Test runner:** `cargo test` (unit + integration tests under each crate's
  `tests/`).
- **Linter:** `cargo clippy` (component installed). **Formatter:** `cargo fmt` /
  rustfmt (installed).
- **GOAL.md constraints that shape the code:** no `unsafe`, no external
  emulation crates, std-only terminal/image output, configurable quirks with
  sane defaults, ~60 Hz timers, ~500–700 instructions/sec, sound = tracked
  beep flag only. Because there are (should be) **no third-party
  dependencies**, builds work fully offline.

## Installed tool versions (verified by running them here)

| Tool     | Version                                    | Path / note |
|----------|--------------------------------------------|-------------|
| cargo    | 1.100.1 (3acc79c0c 2026-11-05)             | `~/.cargo/bin/cargo` |
| rustc    | 1.100.1 (20ddd0171 2026-11-25)             | `~/.cargo/bin/rustc` |
| clippy   | 0.1.100 (20ddd01716 2026-11-25)            | `cargo clippy` |
| rustfmt  | 1.11.0-stable (20ddd01716 2026-11-25)      | `cargo fmt` |
| rustup   | installed, stable toolchain default        | `~/.cargo/bin/rustup` |
| git      | 2.43.0                                     | system |
| `/bin/sh`| **dash** (`/bin/sh -> /usr/bin/dash`)      | POSIX only |

Also present in `~/.cargo/bin` but **not** used by the gate: `cargo-miri`,
`cargo-llvm-cov`. rustup shims live in `~/.cargo/bin`; **non-interactive shells
may not have that directory on `PATH`**, so `verify.sh` prepends it when
`cargo` is otherwise missing.

## Commands (once the workspace exists)

Run these from the workspace root:

```sh
cargo fmt --all -- --check                          # formatting check (cheap lint)
cargo fmt --all                                     # apply formatting
cargo build --workspace --all-targets               # build lib + bin + test targets
cargo test --workspace                              # run all tests
cargo clippy --workspace --all-targets -- -D warnings   # linter; warnings are errors
```

Run the emulator (once `chip8-cli` exists) — automated checks must use the
headless mode, because the TUI needs a real terminal:

```sh
target/debug/chip8-cli --frames N --screenshot out.ppm [--input keys.txt] ROM
target/debug/chip8-cli --tui roms/br8kout.ch8       # interactive play; Esc quits
```

ROM fixtures are already present in `roms/` (sources and licences in
`roms/LICENSES.md`): the Timendus test suite `1-chip8-logo.ch8` …
`7-beep.ch8` (GPL-3.0) and the games `br8kout.ch8`, `danm8ku.ch8` (CC0).

## verify.sh

`./verify.sh` (POSIX sh, `set -eu`) is the single verification entrypoint:

1. Ensures `cargo` is reachable (adds `~/.cargo/bin` to `PATH` if needed);
   prints `cargo --version` / `rustc --version` as a toolchain sanity check.
2. **If `Cargo.toml` is missing → exits non-zero (fail-closed).** With no
   workspace there is nothing to build or test, and per GOAL.md's evidence rule
   a gate must not claim success. **This is the expected result on the current
   bootstrap branch — it is not a tooling failure.** (An earlier branch,
   `openloop/2026-12-10-run3`, chose exit 0 with a "bootstrap state" note
   instead; this script follows the fail-closed convention of this branch's
   previous incarnation and of the mature `openloop/2026-12-10-h2h` branch.)
3. **If `Cargo.toml` exists →** runs, in order, aborting on the first failure:
   `cargo fmt --all -- --check` → `cargo build --workspace --all-targets` →
   `cargo test --workspace` → `cargo clippy --workspace --all-targets -- -D
   warnings` → `scripts/evidence.sh` if that file exists (GOAL.md requires the
   evidence ratchet to run from `verify.sh`). Exits non-zero on any failure.

## Gotchas

- **`target/` is NOT ignored — live risk.** `.gitignore` has no `target/`
  rule; it only ignores generic artifacts (`*.rlib`, `*.rmeta`, `*.o`, …).
  Verified: `git check-ignore target/debug/chip8-cli` exits 1, so the
  extensionless Linux binary would show up as untracked and could be
  committed, violating GOAL.md's "never commit build output or binaries".
  Only `openloop.log` is actually ignored (via `.git/info/exclude`).
  **Fix when scaffolding the workspace: add a `/target/` line to
  `.gitignore`.** Not done here to stay within this task's scope.
- **`roms/` is tracked.** GOAL.md speaks of freely licensed ROMs only; the
  tracked fixtures are the source of truth. Do not add binary ROMs without
  recording source/licence in `roms/LICENSES.md` (suite is GPL-3.0, games
  CC0).
- **`/bin/sh` is dash.** Scripts must be POSIX: no `[[ ]]`, no arrays, no
  `local`, no `source`. Use `[ ]`, `command -v`, functions.
- **No dependencies ⇒ offline.** GOAL.md forbids external emulation crates,
  so `cargo build`/`test`/`clippy` need no network. If a dep is ever added,
  the first build needs network to fetch it.
- **Commit `Cargo.lock`** once it exists (binary workspace; it does not yet).
- **Evidence rule (GOAL.md, most important).** Nothing counts as working
  until real command output is shown. Before feature work, create
  `scripts/evidence.sh` and run it from `verify.sh`: it must run the program
  on known input, save `frame.ppm` + `evidence.txt` into
  `$(git rev-parse --git-dir)/openloop-evidence/`, and fail when the result is
  worse than `evidence.min` (ratchet: raise it, never lower it). Wherever a
  reference exists, compare against it and ratchet the match; a frame after
  scripted input must differ from the frame before it. `verify.sh` already
  hooks `scripts/evidence.sh` in once it exists — never remove that hook.
- **TUI vs headless.** The TUI (`--tui`) needs a real terminal (raw mode via
  `stty`) and is for interactive play only (Esc quits, restores the
  terminal). All automated checks must use `--frames N --screenshot`.
- **Clippy `-D warnings` lints test files too** (from the prior branch's
  lessons): unused consts, `needless_range_loop`, all-lowercase test fn names
  etc. fail the gate with exit 101. Long `assert_eq!` lines also fail
  `fmt --check` — run `cargo fmt --all` before committing.
- **Scratch files** go in `/tmp/opencode` (pre-created, approved).