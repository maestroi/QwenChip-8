# TOOLS.md — toolchain, commands and gotchas for qwenchip-8

Investigated 2026-12-11 on branch `openloop/2026-12-11-v2`. Every version below
was produced by actually running the tool in this workspace, not copied from a
note.

## State of the repo (read this first)

This is a **fresh bootstrap state**. Per `GOAL.md` (goal v2) the project **will
be** a Rust cargo workspace — `chip8-core` (no I/O) + `chip8-cli` (binary) — a
CHIP-8 emulator a person plays in their terminal over SSH: `chip8-cli` opens a
full-screen ROM list, `chip8-cli roms/br8kout.ch8` starts a game directly, and
`chip8-cli --headless --frames N --screenshot out.ppm [--keys keys.txt] ROM`
proves outcomes without a terminal.

Right now there is **no Rust code yet**: no `Cargo.toml`, no `src/`, no tests,
no scripts, no CI. Tracked files are only `GOAL.md`, `REFERENCES.md`,
`.gitignore`, and `roms/` (9 `.ch8` fixtures + `LICENSES.md`). Prior work lines
exist on other branches (`openloop/2026-12-09*`, `-2026-12-10-h2h`,
`-2026-12-10-run3`, `-2026-12-11-goal`, `origin/openloop/2026-12-11-ms`) and
show the intended layout — root `Cargo.toml` with `members = ["chip8-core",
"chip8-cli"]`, `resolver = "2"`, edition 2021, zero dependencies — but this
branch starts clean.

So the build system, test runner and linter are all **Cargo-based and not yet
materialised**. `verify.sh` runs them the moment `Cargo.toml` exists, and
fails closed (see below) until then.

## Language and stack

- **Language:** Rust. Target edition **2021** (what the prior branches'
  `Cargo.toml` used; rustc 1.100 also supports 2024). No `rust-toolchain.toml`
  exists, so `cargo` resolves to the rustup default toolchain
  (`rustup show`: `stable-x86_64-unknown-linux-gnu`, active and default).
- **Build system:** Cargo workspace. Root `Cargo.toml` with
  `members = ["chip8-core", "chip8-cli"]`, `resolver = "2"`.
- **Test runner:** `cargo test` (unit + integration tests under each crate's
  `tests/`).
- **Linter:** `cargo clippy` (component installed), gate runs it with
  `-D warnings`. **Formatter:** `cargo fmt` / rustfmt (installed).
- **GOAL.md constraints that shape the code:** no `unsafe`; no external
  emulation crates; terminal handling std-only or one small crate (e.g.
  crossterm); timers at 60 Hz; per-ROM instruction speeds (Br8kout 7, Danm8ku
  1000, others 15, `--speed N` overrides); sound is a tracked beep flag only,
  no audio output; keypad is the one COSMAC VIP map everywhere. With zero
  third-party dependencies builds work fully **offline**.

## Installed tool versions (verified by running them here)

| Tool     | Version                              | Path / note |
|----------|--------------------------------------|-------------|
| cargo    | 1.100.1 (3acc79c0c 2026-11-05)       | `~/.cargo/bin/cargo` |
| rustc    | 1.100.1 (20ddd0171 2026-11-25)       | `~/.cargo/bin/rustc` |
| clippy   | 0.1.100 (20ddd01716 2026-11-25)      | `cargo clippy` |
| rustfmt  | 1.11.0-stable (20ddd01716 2026-11-25)| `cargo fmt` |
| rustup   | installed, stable default toolchain  | `~/.cargo/bin/rustup` |
| git      | 2.43.0                               | system |
| `/bin/sh`| **dash** (`/bin/sh -> /usr/bin/dash`)| POSIX only |

rustup shims live in `~/.cargo/bin`; **non-interactive shells may not have that
directory on `PATH`**, so `verify.sh` prepends it when `cargo` is otherwise
missing.

## Commands (once the workspace exists)

From the workspace root:

```sh
cargo fmt --all -- --check                            # formatting check (cheap lint)
cargo fmt --all                                       # apply formatting
cargo build --workspace --all-targets                 # build lib + bin + test targets
cargo test --workspace                                # run all tests
cargo clippy --workspace --all-targets -- -D warnings # linter; warnings are errors
```

Run the emulator (once `chip8-cli` exists) — automated checks must use the
headless mode, because the TUI needs a real terminal:

```sh
chip8-cli                                            # full-screen ROM list (TUI)
chip8-cli roms/br8kout.ch8                           # start a game directly
chip8-cli --headless --frames N --screenshot out.ppm [--keys keys.txt] ROM
```

`keys.txt` lines give frame number, keyboard key, press/release. Keypad map
(GOAL.md, everywhere): keyboard `1 2 3 4 / Q W E R / A S D F / Z X C V` = hex
`1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F`, lower and upper case.

ROM fixtures are already tracked in `roms/` (sources and licences in
`roms/LICENSES.md`): the Timendus test suite `1-chip8-logo.ch8` …
`7-beep.ch8` (GPL-3.0, used unmodified as fixtures) and the games
`br8kout.ch8`, `danm8ku.ch8` (CC0, chip8Archive).

## verify.sh

`./verify.sh` (POSIX sh, `set -eu`) is the single verification entrypoint; it
mirrors exactly the CI steps GOAL.md's "Done means" requires (build, tests,
clippy, fmt). Behaviour:

1. Ensures `cargo` is reachable (adds `~/.cargo/bin` to `PATH` if needed);
   prints `cargo --version` / `rustc --version` as a toolchain sanity check.
2. **If `Cargo.toml` is missing → exits non-zero (fail closed).** With no
   workspace there is nothing to build or test, and a gate must not claim
   success without running the checks. **This is the expected result on the
   current bootstrap branch — it is not a tooling failure.** (An earlier
   branch, `openloop/2026-12-10-run3`, chose exit 0 with a "bootstrap state"
   note instead; this script follows the fail-closed convention of
   `openloop/2026-12-11-goal`.)
3. **If `Cargo.toml` exists →** runs, in order, aborting on the first failure:
   `cargo fmt --all -- --check` → `cargo build --workspace --all-targets` →
   `cargo test --workspace` → `cargo clippy --workspace --all-targets -- -D
   warnings`. Exits 0 only when all four pass.

## Gotchas

- **`/bin/sh` is dash.** Scripts must be POSIX: no `[[ ]]`, no arrays, no
  `local`, no `source`. Use `[ ]`, `command -v`, plain functions.
- **`target/` is gitignored** (`.gitignore` line 1: `/target/` — verified with
  `git check-ignore -v target/debug/chip8-cli`, which matches). This fixes a
  live risk the earlier bootstrap branch had; build output cannot be
  committed by accident. `openloop.log` is ignored via `.git/info/exclude`.
- **No dependencies ⇒ offline.** GOAL.md forbids external emulation crates, so
  `cargo build`/`test`/`clippy` need no network. If a dep is ever added
  (crossterm is the only allowed exception), the first build needs network to
  fetch it.
- **Commit `Cargo.lock`** once it exists (binary workspace; it does not yet).
- **Clippy `-D warnings` lints test targets too** (lesson from prior
  branches): unused consts, `needless_range_loop`, all-lowercase test fn names
  etc. fail the gate with exit 101. Long `assert_eq!` lines also fail
  `fmt --check` — run `cargo fmt --all` before committing.
- **roms/ is tracked and licence-bound.** Do not add binary ROMs without
  recording source/licence in `roms/LICENSES.md` (suite is GPL-3.0, games
  CC0). GOAL.md allows only freely licensed ROMs.
- **TUI vs headless.** The interactive TUI needs a real terminal and restores
  it on exit (cursor visible, echo on); Esc returns to the list, Esc in the
  list or `q` quits. All automated checks must use `--headless
  --frames N --screenshot`. Missing/invalid ROM files must give a one-line
  error and exit code 1, never a panic.
- **CI and releases are still owed** (GOAL.md "Done means"): a workflow on
  push/PR running build + tests + clippy + fmt, and a `v*`-tag release
  workflow publishing the linux x86_64 binary with the CHANGELOG section as
  notes (tag must match the `Cargo.toml` version). Neither exists yet.
- **Scratch files** go in `/tmp/opencode` (pre-created, approved).