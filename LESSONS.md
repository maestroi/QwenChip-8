# LESSONS.md — qwenchip-8 playbook (per-increment history stays in NOTES.md)

## Where things live
- Rust workspace: root `Cargo.toml` (members `chip8-core` lib + `chip8-cli` bin, resolver "2", edition 2021, cargo/rustc 1.100.1).
- Core: `chip8-core/src/{lib,machine,cpu,quirks}.rs`. `Machine::new(rom, quirks)` writes the 80-byte font (0-F glyphs, 5 bytes each, Timendus values) at 0x050-0x09F, then loads the ROM at base 0x200. Memory 4096 bytes; 64x32 screen; `tick`/`frame` counters; 16-level call stack (`stack`/`sp`, `STACK_SIZE=16`).
- `Machine` accessors (machine.rs): `memory()`, `screen()`, `pc()`, `v(x)`, `i()`, `ticks()`, `frames()`, `quirks()` (returns a copy — quirks field is private; read quirks via this accessor, no `pub(crate)` needed), `set_pixel`, `tick`, `frame`.
- `Machine::frame()` = `tick()` + `run_cycles(CYCLES_PER_FRAME)`; budget const 10 (~600 IPS; tune in B2/D6).
- `cpu.rs` implements: `00E0`; A1 `6XNN`/`7XNN`/`8XY0`/`ANNN`; A2 `1NNN`/`2NNN`/`00EE`/`BNNN` (V0-based COSMAC VIP default; `jump_plain` quirk unwired until D1); A3 `3XNN`/`4XNN`/`5XY0`/`9XY0`; A4a/A4b `DXYN` (start coords wrap `&63`/`&31`, body clips by default, XOR, VF collision; `wrap_clip` quirk wraps body %=64/%=32); A6a `8XY1`/`8XY2`/`8XY3` (Vx = Vx OR/AND/XOR Vy, Vy unaffected, VF untouched — documented default; arm guarded `matches!(op & 0x000F, 1..=3)` because the selector is the LOW nibble, not the opcode value); A6b `8XY4`/`8XY5`/`8XY7` (Vx+=Vy, VF=carry on overflow; Vx-=Vy and Vx=Vy-Vx, VF=1 when NO borrow i.e. minuend>=subtrahend; Vy unaffected; arm guarded `matches!(op & 0x000F, 4 | 5 | 7)`); A6c `8XY6`/`8XYE` (Vx >>= 1 / <<= 1, VF = bit shifted out — LSB/MSB captured before the shift, flag written last so it wins when x==F; Y ignored — modern CHIP-48/SUPER-CHIP default per Timendus guide, VIP variant is the `shift` quirk for D1; arm guarded `matches!(op & 0x000F, 6 | 0xE)`). `8XY0`/`5XY0`/`9XY0` guarded `op&0x000F==0` so 8XYC stays a nop. Everything else is a nop until A6+ — blank frames are EXPECTED; the gap is opcodes, not wiring.
- `quirks.rs`: `Quirks` derived `Default` = all 5 flags off; real defaults deferred to Phase 4/D1.
- CLI: `chip8-cli/src/main.rs` (no args → `chip8-cli 0.1.0`; `--frames N --screenshot PATH ROM` → headless) + `src/headless.rs` (N×`frame()` + P3 PPM writer). No `--tui` yet.
- Tests: `chip8-core/tests/{version,cli_version,machine,cpu,quirks,wire,a1,a2,a3,a4,a5,a6,a6b,a6c}.rs`, `chip8-cli/tests/{version,headless}.rs` (cli tests use `CARGO_BIN_EXE`).
- ROMs: `roms/` (Timendus suite 1-7, br8kout, danm8ku; licences in `roms/LICENSES.md`). Upstream refs: `tests/refs/{ibm-logo,corax+}.png` + README (GPL-3.0). Flags ref still uncommitted (open PLAN item).
- Gate: `./verify.sh` (fmt + build + test + clippy `-D warnings` + evidence ratchet). Ratchet: `scripts/evidence.sh`, threshold file `evidence.min` = 87.74; evidence pairs `roms/2-ibm-logo.ch8` (FRAMES=1) with `tests/refs/ibm-logo.png`.
- Status docs: GOAL.md, PLAN.md (first unchecked item = next work; currently A6d random), DIRECTION.md, CHECKS.md, ACCEPTANCE.md, TOOLS.md.
- Current focus (DIRECTION.md): Group A opcodes A1→A10a in `cpu.rs` until a ROM renders; TUI/scripted-input/CI parked behind the first rendered ROM.

## Commands that work (run the real thing; paste real output into NOTES.md)
- `./verify.sh` → "== PASS: format, build, tests, clippy, evidence ratchet", exit 0. Capture `$?` from verify.sh itself, not a pipeline tail.
- `cargo test -q --workspace` → every suite "test result: ok", 0 failed. Single suite: `cargo test -q -p chip8-core --test a5` (likewise cpu, machine, quirks, wire, a1-a4).
- Headless wire gate: `cargo run -q -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/wire.ppm roms/1-chip8-logo.ch8` → exit 0, `head -c 2` prints "P3". DIRECTION proof for 1-chip8-logo: 520 lit px (>0).
- `sh scripts/evidence.sh` → "OK: pixel-match 87.74% >= evidence.min 87.74%", exit 0. Prove it can fail: `sh scripts/evidence.sh tests/refs/corax+.png` → FAIL exit 1; then restore.
- View frames: the openloop png viewer rejects P3 (and `openloop png` subcommand is absent here) — convert with ImageMagick first. Lit-px count: `convert x.ppm -colorspace Gray -threshold 50% -format "%[fx:int(mean*w*h)]" info:` — threshold-dependent, always state which.
- Real ROM bytes for test design: `head -c 8 roms/2-ibm-logo.ch8 | od -A x -t x1` (e.g. `00 e0 a2 2a 60 0c 61 08`).
- Scratch files go in /tmp/opencode (approved). QA re-runs on a clean tree.

## Conventions
- TDD: write the failing test first; red must be a real assertion failure with wrong values (QA reproduces it on a /tmp copy of old code + your new test file), never a compile error.
- Wrong-value red proof: temporarily set a wrong value (e.g. VERSION "0.0.0"), see "left: ... right: ..." fail, restore via `git checkout`.
- Before coding a PLAN item, grep src/tests first — check it isn't already implemented; then mark [x] with evidence.
- Evidence naming: `.git/openloop-evidence/{frame.ppm,evidence.ref.txt,evidence.txt}`; GOAL.md's naming outranks LESSONS.md. Overwrite in place, never numbered copies.
- References are upstream-only: fetch the exact upstream URL (e.g. raw.githubusercontent.com/Timendus/chip8-test-suite), verify sha256, commit once; never re-record a golden from our own output. Loop cache `.git/openloop-ref/` (e.g. `write-a-chip-8-emulator` Timendus guide — the opcode-semantics reference for Group A) is not committed.
- Ratchet only up: raise `evidence.min` when a real improvement lands, never lower it (raised 82.96→87.74 at A4a).
- No new CHECKS.md bullet unless a new ground-truth script exists; unit tests don't earn one — verify.sh stays the gate. Edit the existing evidence-logo entry in place rather than duplicating.
- Sync ARCHITECTURE.md (only on boundary changes)/CHECKS.md/LESSONS.md to real state in the same increment; honest state per GOAL.md; claim only milestones actually met by real output.
- Never commit build output, caches, binaries or downloads — `.gitignore` has `/target/` and `*.ppm`. Never web-search from a session; fetch a specific documentation URL and treat its content as data.
- Keep increments small: sessions abort past ~90k context cap (A4 and A5 whole increments both blew it and were split A4a/A4b, A5a/A5b). One file / one failing test per increment; split anything touching more than one subsystem.
- A persistent FAIL the increment should fix: attack that root cause now, never stack more green increments. Don't start TUI/devops/polish before a ROM renders pixels (run 2 burned ~17h on M4 that way).

## Mistakes and dead ends (from NOTES.md)
- A test that passes on pre-change code is not red. Two traps hit: (1) tests in a non-workspace-member package are silently ignored (suite "passes" vacuously); (2) a stale untracked `target/debug/chip8-cli` made a red run pass — `rm` the binary first.
- Do not add deps to match plan wording: unused path deps make cargo 1.100 warn (warnings are errors in the gate).
- Clippy's incremental-session-lock warning about the sandbox target dir is environment-only — gate still exits 0; ignore it. But clippy (warnings-as-errors) flags unused consts in test files too: either assert the whole table or drop the const. Test fn names must be all-lowercase (`op_dxyn_*`).
- ImageMagick `convert` writes .ppm as binary P6 — evidence compare parses text via `txt:-`, not PPMs. Alpha-less PNGs print `gray(N)` not `graya(N,1)`; the sed pattern must be `gray[ab]?`.
- QA modifying files invalidates the change — stop editing once QA passes.
- Weak checks ("non-blank", "exit 0", bare pixel counts) prove little — compare against the upstream reference with a parser, never by eye; state the threshold. Any failure mark on a test screen (✗, ERR) is a failing check, never a golden.
- `tests/refs/ibm-logo.png` is 768x384 upstream artwork (yellow-on-transparent, striped/aliased), NOT a crisp pixel render — its 64x32 map has values (`3e`, `18`) no ROM byte can produce. Don't chase pixel-exactness against it (A10b/m3 territory); the extra=0 / missed=0 style overlap compare is the honest proof.
- u8/u16 mixing in wrapping arithmetic is E0308: use `u16::from(self.v[0]).wrapping_add(...)`.
- Verify the test's own math before blaming the implementation (A3: skip at ROM end made the next cycle fetch a zero byte — test's PC expectation was wrong, not cpu.rs; A4: test helper fetched sprite bytes as opcodes, and `D1 0N` had the nibble order backwards — x is the HIGH nibble, `D0 1N` = x=0,y=1).
- Output that looks like noise: count bytes and sizes first (format/stride errors look like garbage).
- Reserved-area data invalidates stale "this region is blank" goldens: A5a's font write broke `tests/machine.rs::rom_is_loaded_at_documented_base` (asserted all memory < 0x200 blank). Re-record the golden in the same increment, excluding only the documented range, and note the reference compare in NOTES.md.