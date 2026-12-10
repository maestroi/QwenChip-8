# NOTES.md — qwenchip-8 log

## 2026-12-10 — [wire] Workspace scaffold (PLAN Phase 0a item 1, done)

Created root `Cargo.toml` (members `chip8-core`, `chip8-cli`, resolver 2), both crate
manifests at version 0.1.0 (edition 2021), `chip8-core/src/lib.rs` (doc comment only) and
`chip8-cli/src/main.rs` (placeholder: prints usage, exits 1). Committed `Cargo.lock`.

TDD: added `chip8-cli/tests/scaffold.rs` first; against a silent `fn main() {}` placeholder it
failed for a real reason (red), then passed once main.rs printed usage and exited 1:

```
$ cargo test -p chip8-cli --test scaffold        # red phase (placeholder)
thread 'cli_without_rom_fails_with_usage' panicked at chip8-cli/tests/scaffold.rs:11:5:
chip8-cli with no ROM must not exit 0 (got success)
test result: FAILED. 0 passed; 1 failed
```

```
$ cargo test -p chip8-cli --test scaffold        # green phase
test cli_without_rom_fails_with_usage ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Increment command + binary behaviour:

```
$ cargo build --workspace && ls target/debug/chip8-cli
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.03s
target/debug/chip8-cli
$ target/debug/chip8-cli; echo "exit=$?"
usage: chip8-cli [--frames N] [--screenshot OUT.ppm] [--input KEYS.txt] [--tui] <rom.ch8>
exit=1
```

verify.sh is now a real gate (was bootstrap-only): build + tests + fmt + clippy, exit 0:

```
$ sh verify.sh 2>&1 | tail -6; echo "EXIT=$?"
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

== cargo fmt --all -- --check ==
== cargo clippy --workspace --all-targets -- -D warnings ==
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.03s
verify.sh: OK — build, tests, fmt and clippy all passed
EXIT=0
```

Learnings / dead ends:
- `lib.rs` carries no module declarations yet: declaring `memory`/`screen`/`quirks` before the
  files exist would break `cargo build --workspace`, which this increment must pass; declarations
  land with each module file (next increment).
- Kept `chip8-core` out of `chip8-cli`'s dependencies for now — an unused path dependency trips
  cargo's `unused_dependencies` warning (LESSONS: warnings are errors); it goes back in the
  increment where the CLI first calls core.
- rustfmt here wants a trailing newline on every source file; run `cargo fmt --all` before verify.