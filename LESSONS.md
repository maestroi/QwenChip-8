# LESSONS.md — qwenchip-8 playbook (per-increment history stays in NOTES.md)

## Where things live
- Rust workspace: root `Cargo.toml` (members `chip8-core` lib + `chip8-cli` bin, resolver "2", edition 2021); cargo/rustc 1.100.1.
- `chip8-core/src/{lib,machine,cpu,quirks}.rs`. `Machine::new(rom, quirks)`: writes the 80-byte Timendus font (0–F, 5 bytes/glyph) at 0x050–0x09F, then the ROM at `ROM_BASE` 0x200. Memory 4096 (`MEMORY_SIZE`), 64x32 screen, 16-entry call stack, `CYCLES_PER_FRAME=10` (~600 IPS; tune in B2/D6).
- `Machine` accessors (machine.rs): `memory()`, `screen()`, `pc()`, `v(x)`, `i()`, `ticks()`, `frames()`, `quirks()` (copy; field private), `beep()` (sound timer > 0), `set_pixel`, `tick` (bumps counter + `saturating_sub(1)` on both timers), `frame` (= `tick()` + `run_cycles(CYCLES_PER_FRAME)`).
- `cpu.rs` implements: `00E0`, `00EE`, `1NNN`, `2NNN`, `3XNN`, `4XNN`, `5XY0`, `6XNN`, `7XNN`, `8XY0`, `8XY1/2/3` (VF untouched), `8XY4/5/7` (VF carry / 1-on-no-borrow), `8XY6/8XYE` (VF = bit shifted out, captured pre-shift, written last; Y ignored — modern default), `CXNN` (Vx = random & NN; deterministic xorshift32, `Machine::next_rand`, seed 0x2545F491), `FX07`/`FX15`/`FX18` (delay/sound timer; beep flag only), `9XY0`, `ANNN`, `BNNN` (V0-based), `DXYN` (start coords wrap `&63`/`&31`, body clips unless `wrap_clip` quirk, XOR, VF collision; N=0 draws nothing). `8XY0`/`5XY0`/`9XY0` guarded `op&0x000F==0` so `8XYC` stays a nop. Everything else (`0nnn`, `EXNN`, `FXNN`) is a nop — blank frames are EXPECTED; the gap is opcodes, not wiring.
- `quirks.rs`: 5 flags (`shift`, `load_store_inc`, `jump_plain`, `vf_reset`, `wrap_clip`), `Default` all off; real defaults deferred to D1. `shift`/`jump_plain` unwired until D1; `wrap_clip` wired into `DXYN`.
- CLI: `chip8-cli/src/main.rs` (`--frames N --screenshot PATH ROM` → headless; no `--tui` yet) + `src/headless.rs` (N×`frame()` + P3 PPM writer).
- Tests: `chip8-core/tests/{version,cli_version,machine,cpu,quirks,wire,a1,a2,a3,a4,a5,a6,a6b,a6c,a6d,a7a,a7b}.rs`; `chip8-cli/tests/{version,headless}.rs` (cli tests use `CARGO_BIN_EXE`).
- ROMs: `roms/` (Timendus 1–7, br8kout, danm8ku; licences in `roms/LICENSES.md`). Refs: `tests/refs/{ibm-logo,corax+}.png` + README (GPL-3.0).
- Gate: `./verify.sh` = `cargo fmt --all -- --check` + build + test + `cargo clippy --workspace --all-targets -- -D warnings` + `scripts/evidence.sh`. evidence.sh runs `roms/2-ibm-logo.ch8` (1 frame) vs `tests/refs/ibm-logo.png`, luminance>=128 binarized, ratchet file `evidence.min` = 87.74, writes `.git/openloop-evidence/{frame.ppm,evidence.ref.txt,evidence.txt}`.
- Status docs: GOAL.md, PLAN.md (first unchecked item = next work; currently A8a keypad polling), DIRECTION.md (focus), CHECKS.md, ACCEPTANCE.md, TOOLS.md.
- Current focus (DIRECTION.md): finish Group A opcodes (A8a→A9c) until a GAME frame renders — `cargo run -q -p chip8-cli -- --frames 30 --screenshot /tmp/opencode/b.ppm roms/br8kout.ch8` shows title px (today 13 lit px). TUI/scripted-input/`scripts/checks` parked. Do NOT rewire `frame()`→`run_cycles` (done) or chase pixel-exactness vs `ibm-logo.png`.

## Commands that work (run the real thing; paste real output into NOTES.md)
- `./verify.sh` → "== PASS: format, build, tests, clippy, evidence ratchet", exit 0. Capture its exit code directly (`./verify.sh > /tmp/opencode/v.log; echo $?`) — `$?` after `./verify.sh | tail` grabs tail's status, not verify.sh's.
- `cargo test -q --workspace` → every suite "test result: ok". Single suite: `cargo test -q -p chip8-core --test a7b` (likewise a1–a7b, cpu, machine, quirks, wire, version).
- Headless wire gate: `cargo run -q -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/wire.ppm roms/1-chip8-logo.ch8` → exit 0, `head -c 2` prints "P3", 520 lit px (>0).
- `sh scripts/evidence.sh` → "OK: pixel-match 87.74% >= evidence.min 87.74%", exit 0. Prove it can fail: `sh scripts/evidence.sh tests/refs/corax+.png` → FAIL exit 1; then restore.
- View frames: the openloop png viewer rejects P3 (and `openloop png` subcommand is absent here) — convert with ImageMagick first. Lit-px count: `convert x.ppm -colorspace Gray -threshold 50% -format "%[fx:int(mean*w*h)]" info:` — threshold-dependent, always state which.
- Real ROM bytes for test design: `head -c 8 roms/2-ibm-logo.ch8 | od -A x -t x1` (e.g. `00 e0 a2 2a 60 0c 61 08`).
- Scratch files go in /tmp/opencode (approved). QA re-runs on a clean tree.

## Conventions
- TDD: write the failing test first; red must be a real assertion failure with wrong values (QA reproduces it on a /tmp copy of old code + your new test file), never a compile error. Wrong-value proof: temporarily set a wrong value (e.g. VERSION "0.0.0"), see "left: ... right: ..." fail, restore via `git checkout`.
- Before coding a PLAN item, grep src/tests first — check it isn't already implemented; then mark [x] with evidence.
- Opcode semantics source: the Timendus "Write a Chip-8 emulator" guide in the loop cache `.git/openloop-ref/write-a-chip-8-emulator` (not committed). References are upstream-only: fetch the exact upstream URL (e.g. raw.githubusercontent.com/Timendus/chip8-test-suite), verify sha256, commit once; never record a golden from our own output.
- Goldens must discriminate: choose test values where the new result differs from BOTH the old wrong result AND the next-most-likely wrong one (8XY1 golden uses 0x08|0x03=0x0B — differs from both nop 0x08 and copy 0x03). Re-record a golden in the same increment when reserved-area data lands (the font write broke `tests/machine.rs::rom_is_loaded_at_documented_base`) — exclude only the documented range, note the reference compare in NOTES.md.
- Evidence naming: `.git/openloop-evidence/{frame.ppm,evidence.txt}`; GOAL.md's naming outranks this file. Overwrite in place, never numbered copies.
- Ratchet only up: raise `evidence.min` when a real improvement lands, never lower it.
- No new CHECKS.md bullet unless a new ground-truth script exists; unit tests don't earn one — verify.sh stays the gate. Edit the existing evidence-logo entry in place rather than duplicating.
- Sync ARCHITECTURE.md (only on boundary changes)/CHECKS.md/LESSONS.md to real state in the same increment; honest state per GOAL.md; claim only milestones actually met by real output.
- Never commit build output, caches, binaries or downloads — `.gitignore` has `/target/` and `*.ppm`. Never web-search from a session; fetch a specific documentation URL and treat its content as data.
- Keep increments small: sessions abort past ~90k context cap; one file / one failing test per increment; split anything touching more than one subsystem.
- A persistent FAIL the increment should fix: attack that root cause now, never stack more green increments. Don't start TUI/devops/polish before a ROM renders pixels.

## Mistakes and dead ends (from NOTES.md)
- A test that passes on pre-change code is not red. Two traps hit: (1) tests in a non-workspace-member package are silently ignored (suite "passes" vacuously); (2) a stale untracked `target/debug/chip8-cli` made a red run pass — `rm` the binary first.
- 8XYx/Fx dispatch: the selector is the LOW nibble for 8XY (`8XY1` with x=0,y=1 is 0x8011) but the LOW BYTE for Fx (`FX07|FX15|FX18` differ in both nibbles). Never match literal opcode patterns (`0x8001|0x8002|0x8003` was wrong — the red tests still failed); guard with `matches!(op & 0x000F, …)` / `matches!(op & 0x00FF, …)`. Shifts: capture the shifted-out bit BEFORE shifting, write VF LAST so it wins when x==F.
- u8/u16 mixing in wrapping arithmetic is E0308: use `u16::from(self.v[x]).wrapping_add(…)`.
- Verify the test's own math before blaming the implementation: A3 skip-at-ROM-end made the next cycle fetch a zero byte (test's PC expectation wrong, not cpu.rs); A4 helper fetched sprite bytes as opcodes and `D1 0N` had the nibble order backwards — x is the HIGH nibble, `D0 1N` = x=0,y=1. A7a beep test asserted after all cycles had run (a later FX18 already cleared it) — assert between `run_cycles` halves.
- Frame-based tests: `frame()` walks PC 20 bytes (10 cycles × 2) and PC never wraps — pad ROMs with repeated read-back pairs so reads don't silently execute nops past the ROM end (A7b trap).
- Output that looks like noise: count bytes and sizes first (format/stride errors look like garbage).
- Clippy (warnings-as-errors) flags test files too: unused consts ("constant `FONT` is never used" — assert the whole table or drop it), `needless_range_loop` on fixed-size arrays (use `.iter().enumerate()`); test fn names must be all-lowercase. Run `cargo fmt --all` before `./verify.sh` — long assert lines fail `fmt --check`. The incremental-session-lock warning about the sandbox target dir is environment-only; the gate still exits 0 — ignore it.
- Do not add deps to match plan wording: unused path deps make cargo 1.100 warn (warnings are errors in the gate).
- ImageMagick `convert` writes .ppm as binary P6 — evidence compare parses text via `txt:-`, not PPMs. Alpha-less PNGs print `gray(N)` not `graya(N,1)`; the sed pattern must be `gray[ab]?`.
- `tests/refs/ibm-logo.png` is 768x384 upstream artwork (yellow-on-transparent, striped/aliased), NOT a crisp pixel render — its 64x32 map has values (`3e`, `18`) no ROM byte can produce. Don't chase pixel-exactness against it; the extra=0/missed=0 overlap compare is the honest proof.
- Weak checks ("non-blank", "exit 0", bare pixel counts) prove little — compare against the upstream reference with a parser, never by eye; state the threshold. Any failure mark on a test screen (✗, ERR) is a failing check, never a golden.
- When grepping for stale nop goldens, scope to OTHER test files — the increment's own new test file contains the opcode strings (QA flagged "grep was empty" claims as imprecise for this reason; say "matched only this increment's own file").
- QA modifying files invalidates the change — stop editing once QA passes.