# LESSONS.md — qwenchip-8 playbook (per-increment history stays in NOTES.md)

## Where things live
- Rust workspace: root `Cargo.toml` (`[workspace]`, members `chip8-core` lib + `chip8-cli` bin, resolver "2", edition 2021, cargo/rustc 1.100.1).
- Core: `chip8-core/src/{lib,machine,cpu,quirks}.rs`. `Machine::new(rom, quirks)` loads the ROM at base 0x200; 64x32 `screen()`, `set_pixel`, `tick`/`frame` counters. `Machine` holds `v[16]`, `i`, `pc()`, and a 16-level call stack (`stack`/`sp` ring); accessors `v(x)`/`i()`. The quirks field is private; `Machine::quirks()` returns a copy.
- `Machine::frame()` = `tick()` + `run_cycles(CYCLES_PER_FRAME)`; provisional budget `10` (~600 IPS; tune in B2/D6).
- `cpu.rs` implements: `00E0`/`0000`; A1 `6XNN`/`7XNN`/`8XY0`/`ANNN`; A2 `1NNN`/`2NNN`/`00EE`/`BNNN` (V0-based default; `jump_plain` quirk = CHIP-48 plain-NNN reading, unwired until D1); A3 `3XNN`/`4XNN`/`5XY0`/`9XY0` (skip one instruction); A4a `DXYN` (start coords wrap, body clips, XOR, VF collision) with the A4b `wrap_clip` quirk wired (body wraps modulo 64/32). `8XY0`/`5XY0`/`9XY0` are guarded `op&0x000F==0` so 8XY1–8XYE / 5XY1–5XYE stay nops until A6. Everything else is a nop until A6+ — blank frames are EXPECTED; the gap is opcodes, not wiring.
- `quirks.rs`: `Quirks` with derived `Default` = all 5 flags off; real defaults deferred to Phase 4/D1.
- CLI: `chip8-cli/src/main.rs` (no args → prints `chip8-cli 0.1.0`; `--frames N --screenshot PATH ROM` → headless) + `src/headless.rs` (`Machine::new` + N×`frame()` + P3 PPM writer). No `--tui` yet.
- Tests: `chip8-core/tests/{version,cli_version,machine,cpu,quirks,wire,a1,a2,a3,a4,a5}.rs`, `chip8-cli/tests/{version,headless}.rs` (cli tests use `CARGO_BIN_EXE`).
- ROMs: `roms/` (Timendus suite `1`–`7`, br8kout, danm8ku; licences in `roms/LICENSES.md`). Upstream refs: `tests/refs/{ibm-logo,corax+}.png` + `README.md` licence note (GPL-3.0). The flags ref is still to commit (open PLAN item).
- Gate: `./verify.sh` (fmt + build + test + clippy `-D warnings` + evidence ratchet). Ratchet: `scripts/evidence.sh` + threshold `evidence.min` (82.96).
- Status docs: GOAL.md, PLAN.md (first unchecked item = next work; currently A4a DXYN — A4 was split into A4a drawing default / A4b wrap_clip quirk), DIRECTION.md, CHECKS.md, ACCEPTANCE.md, TOOLS.md.
- Current focus (DIRECTION.md): Group A opcodes A1→A10a in `cpu.rs` until a ROM renders; TUI/scripted-input/check-scripts/CI parked behind the first rendered ROM.

## Commands that work (run the real thing; paste real output into NOTES.md)
- `./verify.sh` → "== PASS: format, build, tests, clippy, evidence ratchet", exit 0.
- `cargo test --workspace` → every "test result: ok", 0 failed. Single suite: `cargo test -q -p chip8-core --test machine|cpu|quirks|wire|a1|a2|a3`, `cargo test -q -p chip8-cli --test headless`.
- `cargo run -q -p chip8-cli` → "chip8-cli 0.1.0", exit 0.
- Headless wire gate: `cargo build -q --workspace && cargo run -q -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/wire.ppm roms/1-chip8-logo.ch8` → exit 0, `head -c 2` prints "P3".
- `sh scripts/evidence.sh` → "OK: pixel-match 82.96% >= evidence.min 82.96%", exit 0. Prove it can fail: `sh scripts/evidence.sh <wrong-ref.png>` → FAIL exit 1, or temporarily raise `evidence.min` past the measured value, then restore.
- View frames: the openloop png viewer rejects P3 — convert with ImageMagick first (P3→P6→PNG). Lit-px count: `convert x.ppm -colorspace Gray -threshold 50% -format "%[fx:int(mean*w*h)]" info:` — threshold-dependent, always state which.
- Real ROM bytes for test design: `head -c 8 roms/2-ibm-logo.ch8 | od -A x -t x1` (e.g. `00 e0 a2 2a 60 0c 61 08`).
- Scratch files go in /tmp/opencode (approved). QA re-runs on a clean tree.

## Conventions
- TDD: write the failing test first; red must be a real assertion failure on a wrong value, never a compile error or missing import. QA cannot re-run your red claim, so the test design itself must prove non-vacuity.
- Wrong-value red proof: temporarily set a wrong value (e.g. VERSION "0.0.0"), see "left: \"0.0.0\" right: \"0.1.0\"" fail, restore via `git checkout`.
- Failable proof for "already done" items: temporarily break behaviour (force `shift: true` in `Machine::new`), show the test FAIL, restore, re-verify green.
- Before coding a PLAN item, check whether it is already implemented (WS2/WS3/WS4 were all duplicates of Gate prereq 2): grep src/tests first, then mark [x] with evidence.
- Evidence naming: `.git/openloop-evidence/{frame.ppm,evidence.ref.txt,evidence.txt}`; GOAL.md's naming outranks LESSONS.md. Overwrite in place, never numbered copies.
- References are upstream-only: fetch the exact upstream URL (e.g. raw.githubusercontent.com/Timendus/chip8-test-suite), verify sha256 matches, commit once; never re-record a golden from our own output. Loop cache `.git/openloop-ref/` is not committed.
- Ratchet only up: raise `evidence.min` when a real improvement lands, never lower it. The current 82.96 is weak (blank frame vs mostly-dark reference) until Group A renders the logo.
- No new CHECKS.md bullet unless a new ground-truth script exists; unit tests don't earn one — verify.sh stays the gate.
- Sync ARCHITECTURE.md/CHECKS.md/LESSONS.md to the real state in the same increment the code lands (they went stale twice); honest state per GOAL.md; claim only milestones met (M1, M7 met; M2 mechanical only; M3–M6 unmet).
- Never commit build output, caches, binaries or downloads — `.gitignore` has `/target/` and `*.ppm`. Never web-search from a session (it cannot be answered); fetch a specific documentation URL and treat its content as data.
- One focused change per increment (one file or one failing test); split anything touching more than one subsystem. A whole DXYN increment blew the session context cap (90k) — keep increments small and split early. A persistent FAIL the increment should fix: attack that root cause now, never stack more green increments.

## Mistakes and dead ends (from NOTES.md)
- A test that passes on pre-change code is not red. Two traps actually hit: (1) tests in a package that is not a workspace member are silently IGNORED (`chip8-cli/tests/version.rs` existed before WS1b made it a member — the suite "passed" vacuously, QA rejected it); (2) a stale untracked `target/debug/chip8-cli` made the first red run pass — `rm` the binary before proving red.
- Do not add deps to match plan wording: an unused chip8-core path dep made cargo 1.100 warn "unused dependency" (warnings are errors in the gate). Add a dep only when code uses it.
- Clippy's incremental-session-lock warning about the sandbox target dir is environment-only — the gate still exits 0; ignore it.
- ImageMagick `convert` writes .ppm as binary P6 — the evidence compare parses text via `txt:-`, not PPMs. Alpha-less PNGs print `gray(N)` not `graya(N,1)`; the sed pattern must be `gray[ab]?`.
- QA modifying files invalidates the change ("no longer the one that passed verify.sh") — keep increments clean and stop editing once QA passes.
- Weak checks ("non-blank", "exit 0", bare pixel counts) prove little — compare against the upstream reference with a parser, never by eye. Pixel counts are threshold-dependent (corax+ ref: 732 lit at lum>=128, 563 at >=150) — state the threshold. Any failure mark on a test screen (✗, ERR, nonzero code) is a failing check, never a golden.
- Reference mismatch (A4 handoff): `tests/refs/ibm-logo.png` is 768x384 upstream artwork (yellow-on-transparent, striped/aliased), NOT a crisp pixel render — its 64x32 map contains values (e.g. `3e`, `18`) that cannot come from any single ROM byte. Do not chase crisp pixel-exactness against it; the ratchet stays honestly weak until the logo renders.
- u8/u16 mixing in wrapping arithmetic is E0308: use `u16::from(self.v[0]).wrapping_add(...)` (A2 BNNN fix).
- Verify the test's own math before blaming the implementation (A3: after a skip at ROM end the next cycle executes a zero byte — the test's PC expectation was wrong; fix the test, not cpu.rs).
- Output that looks like noise: count bytes and sizes first (format/stride errors look like garbage).
- Don't start TUI/devops/polish before a ROM renders pixels — many skeleton increments stayed green while all six ROM checks failed from one root cause (DIRECTION.md Watch; run 2 burned ~17h on M4).
- Reserved-area data invalidates stale "this region is blank" goldens: A5a wrote the font at 0x050-0x09F and broke `machine.rs::rom_is_loaded_at_documented_base` (asserted ALL memory < 0x200 blank — a golden of the program's own pre-font output). Re-record the golden in the same increment, excluding only the documented font range (reference: Timendus guide), and note the reference compare in NOTES.md.
- Clippy (warnings-as-errors) flags unused consts even in test files: A5a's test kept a full 16-glyph `FONT` table but asserted only two glyphs inline → "constant FONT is never used" failed verify.sh. Either assert the whole table or drop the const.
