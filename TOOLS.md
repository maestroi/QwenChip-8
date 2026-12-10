# TOOLS.md — toolchain, commands and gotchas for qwenchip-8

Investigated 2026-12-11 on branch `openloop/2026-12-11-ms` at commit `f73b95c`.
Everything in the "Installed tool versions" table was produced by actually running
the tool in this workspace.

## State of the repo (read this first)

This is a **fresh bootstrap state**. Per `GOAL.md` the project **will be** a Rust
cargo workspace — `chip8-core` (library) + `chip8-cli` (binary) — a CHIP-8 emulator
that passes the community test ROMs and is playable headlessly / in a terminal.

Right now there is **no Rust code yet**. The only tracked files are:

```
.gitignore
GOAL.md
roms/1-chip8-logo.ch8 … roms/7-beep.ch8   (Timendus test suite, GPL-3.0)
roms/br8kout.ch8, roms/danm8ku.ch8        (games, CC0)
roms/LICENSES.md
```

There is **no `Cargo.toml`, no `src/`, no tests, no CI, no Makefile, no git hooks**.
`target/` holds stale artifacts from earlier aborted runs but is untracked. Prior
work lines exist on other branches (`openloop/2026-12-09*`, `-2026-12-10-h2h`,
`-2026-12-10-run3`) and show the intended layout, but this branch starts clean.

So: the build system, test runner and linter are all **Cargo-based and not yet
materialised**. `verify.sh` is written to run them the moment `Cargo.toml` exists.

## Language and stack

- **Language:** Rust. Target edition **2021** (the prior `chip8-core/Cargo.toml` used
  it; rustc 1.100 also supports 2024). No `rust-toolchain.toml`, so the installed
  stable toolchain below is what `cargo` resolves to.
- **Build system:** Cargo workspace. Root `Cargo.toml` with `members = ["chip8-core",
  "chip8-cli"]`, `resolver = "2"` (this is the shape used on the prior branches).
- **Test runner:** `cargo test` (unit + integration tests under each crate's `tests/`).
- **Linter:** `cargo clippy` (component installed). **Formatter:** `cargo fmt` /
  rustfmt (installed).
- **Constraints from GOAL.md** that shape the code (not the tooling, but they affect
  what "passing" means): no `unsafe`, no external emulation crates, std-only for
  terminal/image output, quirks configurable, sound is just a tracked flag. Because
  there are (should be) **no third-party dependencies**, builds work fully offline.

## Installed tool versions (verified by running them here)

| Tool    | Version                                   | Path |
|---------|-------------------------------------------|------|
| cargo   | 1.100.1 (3acc79c0c 2026-11-05)            | `~/.cargo/bin/cargo` |
| rustc   | 1.100.1 (20ddd0171 2026-11-25)            | `~/.cargo/bin/rustc` |
| clippy  | 0.1.100 (`cargo clippy` / `clippy-driver`)| `~/.cargo/bin/cargo-clippy` |
| rustfmt | 1.11.0-stable (`cargo fmt`)               | `~/.cargo/bin/rustfmt` |
| git     | 2.43.0                                    | system |
| `/bin/sh` | **dash** (`/bin/sh -> /usr/bin/dash`)   | — POSIX only |

`rustc`, `cargo`, `cargo clippy --version` and `cargo fmt --version` all run and
report the versions above. rustup shims live in `~/.cargo/bin`; **non-interactive
shells may not have that directory on `PATH`**, so `verify.sh` prepends it when
`cargo` is otherwise missing.

## Commands (once the workspace exists)

Run these from the workspace root:

```sh
cargo fmt --all -- --check                      # formatting check (cheap lint)
cargo fmt --all                                 # apply formatting
cargo build --workspace --all-targets           # build lib + bin + test targets
cargo test --workspace                          # run all tests
cargo clippy --workspace --all-targets -- -D warnings   # linter; warnings are errors
```

Run the emulator (once `chip8-cli` exists) — automated checks must use the headless
mode, because the TUI needs a real terminal:

```sh
target/debug/chip8-cli --frames N --screenshot out.ppm   # headless; what checks use
target/debug/chip8-cli --input keys.txt roms/<game>.ch8  # scripted input
target/debug/chip8-cli --tui roms/danm8ku.ch8            # terminal play; Esc quits
```

ROM fixtures are already present in `roms/` (see `roms/LICENSES.md` for sources and
licences): the Timendus test suite `1-chip8-logo.ch8` … `7-beep.ch8` and the games
`br8kout.ch8`, `danm8ku.ch8`.

## verify.sh

`./verify.sh` (POSIX sh, `set -eu`) is the single verification entrypoint. Behaviour:

1. Ensures `cargo` is reachable (adds `~/.cargo/bin` to `PATH` if needed); prints
   `cargo --version` / `rustc --version` as a toolchain sanity check.
2. **If `Cargo.toml` is missing → exits non-zero.** With no workspace there is
   nothing to build or test, and a gate must not claim success (fail-closed). This
   is the *expected* result on the current bootstrap branch — it is not a tooling
   failure. (The prior `openloop/2026-12-10-run3` branch instead exited **0** here
   with a "bootstrap state" note; if you prefer fail-open, change the
   `[ -f Cargo.toml ]` guard to `exit 0`. Both are documented; this script chose
   fail-closed to honour GOAL.md's evidence rule and "exits non-zero on failure".)
3. **If `Cargo.toml` exists →** runs, in order and aborting on the first failure:
   `cargo fmt --all -- --check` → `cargo build --workspace --all-targets` →
   `cargo test --workspace` → `cargo clippy --workspace --all-targets -- -D warnings`
   → `scripts/evidence.sh` if that file exists (GOAL.md requires the evidence
   ratchet to run from `verify.sh`). Exits non-zero on any failure.

## Gotchas

- **`target/` is NOT ignored — this is a live risk.** `.gitignore` has no `target/`
  rule; it only ignores generic artefacts (`*.rlib`, `*.rmeta`, `*.o`, …). Verified:
  a stray/no-extension file under `target/` (e.g. the Linux binary
  `target/debug/chip8-cli`, which has no `.exe`) shows up as **untracked** and could
  be committed, violating GOAL.md's "never commit build output or binaries". Only
  `openloop.log` is actually ignored (via `.git/info/exclude`). **Recommended fix
  when the workspace is scaffolded: add a `target/` line to `.gitignore`** (the prior
  run3 branch did exactly this). Not done here to stay within this task's scope.
- **`roms/` is tracked, contrary to GOAL.md.** GOAL.md says the ROMs are
  "git-ignored; never commit them", but they are committed (commit `f73b95c`) and
  `.gitignore` does not ignore `roms/`. Treat the tracked fixtures as the source of
  truth; do not add new binary ROMs without recording source/licence in
  `roms/LICENSES.md`.
- **`/bin/sh` is dash.** Scripts must be POSIX: no `[[ ]]`, no arrays, no `local`,
  no `source`. Use `[ ]`, `command -v`, and functions.
- **No dependencies ⇒ offline.** GOAL.md forbids external emulation crates, so
  `cargo build`/`test`/`clippy` need no network. If a dep is ever added, the first
  build needs network to fetch it.
- **Commit `Cargo.lock`.** This is a binary workspace, so `Cargo.lock` should be
  committed once it exists (it does not yet).
- **Evidence rule (GOAL.md, most important).** A colour count or a blank frame proves
  nothing. The ratchet (`scripts/evidence.sh`, `evidence.min` under
  `$(git rev-parse --git-dir)/openloop-evidence/`) must only ever improve, and a
  frame after scripted input must differ from the frame before it. `verify.sh`
  already hooks `scripts/evidence.sh` in once it exists — never remove that hook.
- **TUI vs headless.** All automated checks must use `--frames N --screenshot`; the
  TUI needs a real terminal and is for interactive play only (Esc quits).