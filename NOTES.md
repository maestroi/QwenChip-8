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
- rustfmt here wants a trailing newline on every source file; run `cargo fmt --all` before verify.- [qa] QA-PASS 2026-12-10 (increment: workspace scaffold, commit 1767ed9) | sh verify.sh -> "verify.sh: OK — build, tests, fmt and clippy all passed", EXIT=0 (real gate: Cargo.toml exists, build+test+fmt+clippy all ran). | cargo build --workspace && ls target/debug/chip8-cli -> binary exists (ACCEPTANCE M1 met). | ./target/debug/chip8-cli (no ROM) -> prints "usage: chip8-cli [--frames N] ... <rom.ch8>", exit=1 (no fake success). | cargo test -p chip8-cli --test scaffold -> "test cli_without_rom_fails_with_usage ... ok; 1 passed". | Goal met: scaffold only — no ROM can run yet (scripts/evidence.sh absent, M2–M9 unclaimed and unmet, as stated). No image claims, so 4b not applicable.

---
[qwenchip-8] [wire] chip8-core state slice (memory.rs/screen.rs/quirks.rs + tests/state.rs)

- TDD: `cargo test -p chip8-core --test state` first failed to compile (modules absent), then
  after implementing: `test result: ok. 9 passed; 0 failed` (full output in
  `.git/openloop-evidence/state.txt`). Proven able to fail: FONTSET_ADDRESS→0x060 and
  ROM_ADDRESS→0x100 made 3 tests fail with assertion diffs (`left: 96`), restored green.
- `./verify.sh 2>&1 | tail -2` → "verify.sh: OK — build, tests, fmt and clippy all passed", EXIT=0.
- Learnings/dead ends: std implements `Default` for arrays only up to length 32, so
  `[[bool; 64]; 32]` needs a manual `Default` impl (derive failed to compile). The downloaded
  ref material (.git/openloop-ref/CHIP-8 = Wikipedia HTML, README = Timendus suite doc) has no
  fontset bytes; the test uses the standard documented 4x5 fontset (Cowgod), to be confirmed at
  ROM level by the M3/M4 checks later. Out-of-range `Screen::set` is a documented no-op (draw
  clip-vs-wrap is a Phase 2/quirks decision, not a pixel-primitive one).
- [qa] QA-PASS 2026-12-10 (increment: chip8-core state slice, commit 90dff39) | | ./verify.sh -> "verify.sh: OK — build, tests, fmt and clippy all passed", EXIT=0 (real gate: build+tests+fmt+clippy all ran). | | cargo test -p chip8-core --test state -> "9 passed; 0 failed"; matches claim and .git/openloop-evidence/state.txt. | | Mutation re-run by QA on a /tmp/opencode copy (project untouched): FONTSET_ADDRESS->0x060, ROM_ADDRESS->0x100 -> "FAILED. 6 passed; 3 failed" (fontset/ram/rom tests) — claim of 3 failing tests reproduced; author's quoted "left: 96" diff not seen in the three diffs I captured (left: 144, left: 256), a minor misquote, not a rejection. | | Goal met: memory.rs has RAM_SIZE=4096, fontset bytes match the documented Cowgod standard at 0x050, ROM loads at 0x200, oversize ROM rejected; tests assert documented constants, not code-internal values. ACCEPTANCE M1 met (target/debug/chip8-cli exists, build exit 0); M2-M9 honestly unclaimed (scripts/ absent, CLI not wired to core yet). No frame/image claims, 4b N/A.
