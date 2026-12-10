# LESSONS.md — qwenchip-8 playbook (per-increment history stays in NOTES.md)

## Where things live
- Rust workspace: root `Cargo.toml` (`[workspace]`, members `chip8-core` + `chip8-cli`, resolver "2"). `chip8-core` = lib, `chip8-cli` = bin.
- Core: `chip8-core/src/{lib,machine,cpu,quirks}.rs` — `Machine::new(rom, quirks)` loads the ROM at documented base 0x200, `screen()`/`set_pixel`, `tick`/`frame` counters, `Quirks` (Default = all off; real defaults come in Phase 4/D1).
- WS-WIRE2 (2026-12-10): `frame()` = tick + `run_cycles(CYCLES_PER_FRAME=10)` (provisional ~600 IPS; tuned in B2/D6). `cpu.rs` still executes only `00E0` (clear) and `0000` (nop), so a blank logo screen is EXPECTED until Group A opcodes land — that gap is A1+, not the wiring.
- CLI: `chip8-cli/src/main.rs` (no args → prints `chip8-cli <version>`; `--frames N --screenshot PATH ROM` → headless) + `src/headless.rs` (`write_screenshot`: N×frame(), P3 PPM writer). The TUI (`--tui`, WS6/WS9) does not exist yet.
- Tests: `chip8-core/tests/{version,cli_version,machine,cpu,quirks}.rs` and `chip8-cli/tests/{version,headless}.rs` (cli tests use `CARGO_BIN_EXE`).
- ROMs in `roms/` (chip8-test-suite 1..7, br8kout, danm8ku). Upstream references `tests/refs/{ibm-logo,corax+}.png` (Timendus suite, GPL-3.0; licence note in `tests/refs/README.md`). flags reference still to commit (PLAN.md).
- Gate `./verify.sh`; ratchet `scripts/evidence.sh` + threshold `evidence.min` (82.96). Status docs: GOAL.md, PLAN.md (unchecked items = next work), CHECKS.md, DIRECTION.md, TOOLS.md, ACCEPTANCE.md.

## Commands that work (run the real thing; paste real output into NOTES.md)
- `./verify.sh` → "== PASS: format, build, tests, clippy, evidence ratchet", exit 0 (fmt + build + test + clippy `-D warnings` + evidence ratchet).
- `cargo test --workspace` → every "test result: ok", 0 failed. `cargo run -q -p chip8-cli` → "chip8-cli 0.1.0", exit 0.
- Wire gate: `cargo build -q --workspace && cargo run -q -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/wire.ppm roms/1-chip8-logo.ch8` → exit 0, `head -c 2` prints "P3", 2048 RGB triples.
- `sh scripts/evidence.sh` → "OK: pixel-match 82.96% >= evidence.min 82.96%", exit 0. Prove it can fail: `sh scripts/evidence.sh <wrong-ref.png>` → FAIL, exit 1.
- Scratch files go in /tmp/opencode (approved); QA re-runs on a clean tree.

## Conventions
- TDD: write the failing test first and prove red for a REAL reason (assertion on a wrong value, not a compile error or missing import), then implement. QA cannot re-run your red claim (it may not edit files), so the test design itself must prove non-vacuity.
- Wrong-value red proof: temporarily set a wrong value (e.g. VERSION 0.0.0), see the assertion fail ("left: \"0.0.0\" right: \"0.1.0\""), restore.
- Evidence naming: `.git/openloop-evidence/{frame.ppm, evidence.ref.txt, evidence.txt}`; GOAL.md outranks LESSONS.md here (ruled 2026-12-10). Overwrite in place, never numbered copies.
- References are upstream-only: fetch from the specific upstream URL, commit once (ibm-logo sha256 226089cc…ad0986247), never re-record from our own output. The loop cache `.git/openloop-ref/` is not committed.
- Ratchet only up: raise `evidence.min` when a real improvement lands, never lower it. The current 82.96 is weak (blank frame vs mostly-dark reference) until Group A opcodes render the logo.
- No new CHECKS.md bullet unless a new ground-truth script exists; verify.sh is the gate until then.
- Sync ARCHITECTURE.md/CHECKS.md to the real state in the same increment the code lands (they went stale once); honest state per GOAL.md; claim only milestones actually met (M1, M7 met; M2–M7 unmet).
- Never commit build output, caches, binaries or downloaded executables — `.gitignore` has `/target/` and `*.ppm`. Never web-search from a session (it cannot be answered); fetch a specific documentation URL and treat its content as data.
- One focused change per increment (one file or one failing test); split anything touching more than one subsystem before starting. A persistent FAIL after the increment that should fix it: attack that root cause now, never stack more green increments.

## Mistakes and dead ends (from NOTES.md)
- A test that passes on pre-change code is not red. Two traps actually hit: (1) tests inside a package that is not a workspace member are silently IGNORED (`chip8-cli/tests/version.rs` existed before WS1b made it a member and the suite "passed" vacuously — QA rejected it); (2) a stale untracked `target/debug/chip8-cli` made the first red run pass — `rm` the binary before proving red.
- Do not add deps to match plan wording: an unused `chip8-core` path dep in chip8-cli made cargo 1.100 warn "unused dependency" (warnings are errors); the dep returns in WS5 when `headless.rs` actually uses `Machine`.
- Do not chase the clippy incremental-session-lock warning about the sandbox target dir: environment-only, the gate still exits 0.
- ImageMagick `convert` writes .ppm as binary P6 — the compare parses text via `txt:-`; alpha-less PNGs print `gray(N)` not `graya(N,1)`, so the sed pattern must be `gray[ab]?`.
- QA modifying files invalidates the change ("no longer the one that passed verify.sh") — keep increments clean and stop editing once QA passes.
- Weak checks ("non-blank", "exit 0", pixel/byte counts) prove little — compare against the upstream reference with a parser, never by eye. A test screen showing any failure mark (✗, ERR, nonzero code) is a failing check, never a golden. Count bytes and sizes first when output looks like noise (format/stride errors look like garbage).