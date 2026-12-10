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

---
[qwenchip-8] [wire] emulator slice: Emulator::new + step() for 00E0/0000 (+ tests/emulator.rs)

- TDD: `cargo test -p chip8-core --test emulator` first failed to compile (no `emulator`
  module), then after implementing: `test result: ok. 4 passed; 0 failed` (full output in
  `.git/openloop-evidence/emulator.txt`). Proven able to fail: mutating `00E0 => screen.clear()`
  to a no-op → `2 passed; 2 failed` with assertion panics; restored green. `./verify.sh` →
  "verify.sh: OK — build, tests, fmt and clippy all passed", EXIT=0.
- Boundary change (ARCHITECTURE.md updated, reason recorded there): `Emulator::new` returns
  `Result<Self, MemoryError>` instead of `Self` — `Memory::load_rom` already rejects oversize
  ROMs, so the constructor propagates that failure rather than panicking or ignoring it.
- Learnings/dead ends: untracked files are NOT restored by `git checkout --` — the mutation
  check above briefly left the mutant in place until caught by `git status --short`; verify
  the restore (grep the line) before trusting a later run. Cycles-per-instruction is a design
  constant (1), not a reference value; the 60 Hz timer accuracy that will consume it is Phase 2.
- [qa] QA-PASS 2026-12-10 (increment: emulator slice 00E0/0000, commit 8f5f72f) | ./verify.sh -> "verify.sh: OK — build, tests, fmt and clippy all passed", EXIT=0; target/debug/chip8-cli exists (ACCEPTANCE M1 met; M2-M9 honestly unclaimed, no CLI wiring yet). | cargo test -p chip8-core --test emulator -> "4 passed; 0 failed", matches .git/openloop-evidence/emulator.txt verbatim. | Mutation re-run by QA on /tmp/opencode copy (project untouched, git status clean): 00E0 arm -> no-op -> "FAILED. 2 passed; 2 failed" with panic "00E0 must clear pixel (3,4)" — the "proven able to fail" claim reproduced exactly. | Goal met at core level: step() on 00E0 clears set pixels and 0000+nop-then-CLS ordering tested; Result<Self, MemoryError> boundary change recorded in ARCHITECTURE.md. No frame/image claims, 4b N/A. No misquotes found.
---
[qwenchip-8] [wire] chip8-cli headless + PPM: --frames/--screenshot + headless.rs (tests/headless.rs)

- TDD: `cargo test -p chip8-cli --test headless` first failed to compile (no `chip8_cli` lib
  target / no headless module) — red; after implementing: `test result: ok. 3 passed; 0 failed`.
  The CLS test then exposed a REAL core bug: `fetch` did not mask PC to 12 bits, so a ROM running
  off its end made `Memory::read` panic ("index out of bounds: the len is 4096 but the index is
  4096"). Added red core test `step_wraps_pc_at_ram_end` (chip8-core/tests/emulator.rs: FAILED on
  the unmasked fetch), fixed `fetch` to wrap at RAM_SIZE, then `cargo test --workspace` all green
  (3+1+5+9 passed). `./verify.sh` → "verify.sh: OK — build, tests, fmt and clippy all passed",
  EXIT=0.
- End-to-end (PLAN's command, real output): `printf '\x00\xe0' > /tmp/opencode/cls.ch8 &&
  target/debug/chip8-cli --frames 60 --screenshot /tmp/opencode/cls.ppm /tmp/opencode/cls.ch8` →
  "ran 60 frames of /tmp/opencode/cls.ch8 (2 bytes); screenshot written to /tmp/opencode/cls.ppm",
  EXIT=0; file is 6157 bytes = 13-byte "P6\n64 32\n255\n" header + 6144 pixel bytes, all zero
  (cmp against the documented all-black stream: identical). CHECKS.md bullet **cls-frame** added;
  seen red on purpose: corrupting one pixel byte → cmp exit 1; P5 header → cmp exit 1. Evidence:
  `.git/openloop-evidence/cls-frame.txt` + `cls-frame.ppm`.
- Boundary change (ARCHITECTURE.md updated, reason there): chip8-cli now has a `lib` target
  (`src/lib.rs` → `pub mod headless`) because TDD integration tests need the crate's public API —
  a bin-only crate cannot be imported by `tests/`. argv/file I/O stays in `main.rs`.
- Learnings/dead ends: `MemoryError` has no `Display` impl, so main.rs formats it with `{e:?}`.
  The PC-wrap bug was invisible to the 00E0/0000 unit tests (few steps, PC never left RAM) — only
  the 60-frame × 500-instruction frame budget exposed it; budget constants (INSTRUCTIONS_PER_FRAME
  = 500, DEFAULT_FRAMES = 60) are design choices, documented as such in headless.rs.
- [qa] QA-PASS 2026-12-10 (increment: chip8-cli headless + PPM, commit 4af52c6) | ./verify.sh -> "verify.sh: OK — build, tests, fmt and clippy all passed", EXIT=0; cargo test --workspace -> 3+1+5+9 passed, 0 failed, matches NOTES verbatim. | Quoted end-to-end run reproduced exactly: chip8-cli --frames 60 --screenshot /tmp/opencode/cls.ppm on a 2-byte CLS ROM -> exit 0, 6157 bytes = 13-byte "P6\n64 32\n255\n" header + 6144 bytes, cmp vs /dev/zero identical; PNG view is a fully black frame. | PC-wrap fix proven behaviour-changing on a /tmp copy (project untouched): removing the mask in fetch -> step_wraps_pc_at_ram_end FAILED with "index out of bounds: the len is 4096 but the index is 4096", the exact panic NOTES.md quotes. | ACCEPTANCE.md: M1 met (binary exists); M2-M9 not claimed by this increment and correctly open — no real-ROM frames or evidence.sh ratchet yet. Boundary change (chip8-cli lib target) and CHECKS.md cls-frame bullet both present. No misquotes found.
---
[qwenchip-8] [wire] scripts/evidence.sh v0: headless run -> per-check + aggregate evidence files, evidence.min ratchet

- TDD: wrote `scripts/test_evidence.sh` FIRST; ran it against the old code ->
  "test_evidence.sh: FAIL: scripts/evidence.sh exited non-zero" (`sh scripts/evidence.sh` then:
  "sh: 0: cannot open scripts/evidence.sh: No such file", EXIT=2). After implementing:
  "test_evidence.sh: PASS — evidence.sh v0 wrote cls-frame/frame/evidence artifacts, evidence.min=6157".
  The test asserts exact values (evidence.min == 6157, byte-identical frame vs the constructed
  documented stream), not just exit 0. A POSIX test script is the standalone-test analog here:
  the increment adds a shell script, and no Rust/Go/Python file can exercise it.
- Evidence run (real output): `sh scripts/evidence.sh` ->
  "evidence.sh: cls-frame: PASS (matched 6157 bytes, evidence.min=6157)" /
  "evidence.sh: OK — evidence ratchet at 6157", EXIT=0. The 2-byte CLS ROM verified with
  `printf '\000\340' > ... && od -An -tx1` -> " 00 e0". Artifacts written to
  .git/openloop-evidence/: cls-frame.ppm, cls-frame.ref.ppm, cls-frame.txt, frame.ppm,
  evidence.txt, evidence.min. Reference stream is constructed from the documented Netpbm P6 +
  CLS semantics (header + 6144 zeros), never copied from our own output.
- Proved the check can fail (deliberately wrong output): mutated `headless.rs` blank-pixel
  `else { 0 }` -> `else { 1 }`, rebuilt -> "evidence.sh: cls-frame: FAIL (matched 13 bytes,
  evidence.min=6157)" / "evidence.sh: FAIL — cls-frame regression", EXIT=1, and evidence.min
  stayed 6157 (ratchet never lowers). Restored with `git checkout --` (verified: `git status
  --short | grep -c headless.rs` -> 0; line 49 back to `else { 0 }`), rerun -> PASS, EXIT=0.
- `./verify.sh` (real output, tail): "== scripts/evidence.sh ==" / "evidence.sh: cls-frame:
  PASS (matched 6157 bytes, evidence.min=6157)" / "evidence.sh: OK — evidence ratchet at 6157" /
  "verify.sh: OK — build, tests, fmt and clippy all passed", EXIT=0. CHECKS.md bullet
  **evidence-ratchet** added; LESSONS.md line about evidence.sh not existing updated.
- Learnings/dead ends: no ARCHITECTURE.md boundary change needed — evidence.sh only invokes the
  CLI binary and writes under .git/, matching the documented interface. v0 metric is matched
  bytes over the whole 6157-byte file (header included), so a corrupted header also trips the
  ratchet; test-ROM checks will join later with recorded .ref.ppm comparisons (ratchet-only
  until a reference exists, per LESSONS).
- [qa] QA-PASS 2026-12-10 (increment: scripts/evidence.sh v0, commit f347470) | ./verify.sh -> "evidence.sh: cls-frame: PASS (matched 6157 bytes, evidence.min=6157)" / "OK — evidence ratchet at 6157" / "verify.sh: OK", EXIT=0 — matches NOTES verbatim; git status clean. | sh scripts/evidence.sh -> PASS EXIT=0; .git/openloop-evidence/ has cls-frame.ppm/.ref.ppm/.txt, frame.ppm, evidence.txt, evidence.min=6157; sh scripts/test_evidence.sh -> "PASS — evidence.min=6157". | Mutation reproduced on /tmp/opencode copy (project untouched, then deleted): else { 0 } -> else { 1 } -> "cls-frame: FAIL (matched 13 bytes, evidence.min=6157)" / "FAIL — cls-frame regression", EXIT=1, ratchet stayed 6157 — the can-fail claim is real. | Frame viewed (openloop png -> /tmp/qa-frame.png): fully black 64x32; header is "P6\n64 32\n255\n" (13 bytes) and the 6144 pixel bytes are all zero — matches the all-black CLS reference. | ACCEPTANCE.md: M1 and M9 met by real output (evidence.sh exists, writes frame.ppm+evidence.txt, reference-compare, fails on regression, verify.sh calls it, output pasted in NOTES.md); M2-M8 correctly open. No misquotes; CHECKS.md evidence-ratchet and LESSONS.md updates present.

## 2026-12-10 — increment: scripts/checks/run.sh (check runner, PLAN Phase 0)
- TDD: wrote `scripts/test_run_checks.sh` FIRST; red on old code:
  "test_run_checks.sh: FAIL: scripts/checks/run.sh does not exist" EXIT=1. After
  implementing: "test_run_checks.sh: PASS — run.sh prints Mn PASS/FAIL, known-open
  gates exit code, empty dir exits 0" EXIT=0. Test asserts exact values (sandbox fake
  m1.sh exit 0 / m2.sh exit 1 → "M1: PASS"/"M2: FAIL", exit 1 unlisted, exit 0 with
  "M2" in known-open.txt, known-open auto-created, empty dir → exit 0 "no m*.sh checks")
  — a POSIX test script is the standalone-test analog: no Rust/Go/Python file exercises it.
- Real runs: `sh scripts/checks/run.sh` → "run.sh: no m*.sh checks found — nothing to
  measure yet" EXIT=0 (no m*.sh exist until the next increments); `./verify.sh` tail →
  "evidence.sh: cls-frame: PASS (matched 6157 bytes, evidence.min=6157)" / "verify.sh: OK
  — build, tests, fmt and clippy all passed" EXIT=0.
- Learnings: dash leaves an unmatched glob literal, so `[ -e "$script" ] || continue` is
  required for the empty-dir case; known-open.txt is committed empty as the ledger the
  m*.sh increments will populate (each currently-FAILing milestone gets listed there so
  the runner stays green until the milestone is met). No ARCHITECTURE.md boundary change:
  the runner only shells out to sibling m*.sh scripts and writes known-open.txt beside itself.
- [qa] QA-PASS 2026-12-10 (increment: scripts/checks/run.sh, commit 2badb58) | sh scripts/checks/run.sh -> "run.sh: no m*.sh checks found — nothing to measure yet" EXIT=0 — matches NOTES verbatim; known-open.txt committed empty. | sh scripts/test_run_checks.sh -> "test_run_checks.sh: PASS — run.sh prints Mn PASS/FAIL, known-open gates exit code, empty dir exits 0" EXIT=0; I read the test: it genuinely asserts sandbox fake m1(exit 0)/m2(exit 1) -> "M1: PASS"/"M2: FAIL", exit 1 unlisted, exit 0 with M2 in known-open, known-open auto-created, empty dir exit 0. | ./verify.sh -> "evidence.sh: cls-frame: PASS (matched 6157 bytes, evidence.min=6157)" / "verify.sh: OK — build, tests, fmt and clippy all passed" EXIT=0. | Goal met: runner exists, is POSIX-sh, TDD-tested with exact-value assertions; no m*.sh exist yet (next increment per notes) and the runner says so aloud instead of silently passing — behaviour proven in the sandbox test, not just "tests pass". git status clean. No misquotes found.

## 2026-12-10 — increment: scripts/checks/m1.sh (ACCEPTANCE M1 check, PLAN Phase 0)
- TDD: wrote `scripts/test_m1.sh` FIRST; red on old code: "test_m1.sh: FAIL: scripts/checks/
  m1.sh does not exist" EXIT=1. After implementing: "test_m1.sh: PASS — m1.sh passes on the
  built repo and fails where cargo build fails" EXIT=0. Can-fail proven: a sandbox copy with no
  Cargo.toml -> cargo build fails -> m1.sh exit 1 + FAIL (test case 3).
- Real runs: `sh scripts/checks/m1.sh` -> "m1.sh: PASS — cargo build ok, target/debug/chip8-cli
  exists (4748456 bytes)" EXIT=0; `sh scripts/checks/run.sh` -> "M1: PASS" / "run.sh: OK — 1
  check(s) run, no unlisted failure" EXIT=0 (M1 not added to known-open.txt — it is met);
  `./verify.sh` tail -> "evidence.sh: cls-frame: PASS (matched 6157 bytes, evidence.min=6157)" /
  "verify.sh: OK — build, tests, fmt and clippy all passed" EXIT=0.
- Learnings: the plan's "must currently report FAIL" was stale — the binary already exists from
  Phase 0a, so the honest M1 report is PASS; CHECKS.md's "no emulator binary exists" claim fixed
  in the same increment. No ARCHITECTURE.md boundary change: m1.sh only shells out to cargo and
  checks the binary path, nothing new in the module graph.
- [qa] QA-PASS 2026-12-10 (increment: scripts/checks/m1.sh, commit 76d1a30) | sh scripts/checks/m1.sh -> "m1.sh: PASS — cargo build ok, target/debug/chip8-cli exists (4748456 bytes)" EXIT=0; ls -l confirms 4748456 bytes — matches NOTES verbatim. | sh scripts/checks/run.sh -> "M1: PASS" / "run.sh: OK — 1 check(s) run, no unlisted failure" EXIT=0; sh scripts/test_m1.sh -> PASS EXIT=0 (I read it: asserts exit 1+FAIL in a no-Cargo.toml sandbox, real can-fail proof). | ./verify.sh -> "evidence.sh: cls-frame: PASS (matched 6157 bytes, evidence.min=6157)" / "verify.sh: OK — build, tests, fmt and clippy all passed" EXIT=0; git status clean. | Goal met: M1 measured honestly (build+binary, exit 0/1); the plan's "must report FAIL" was stale (binary pre-existed, proven by evidence.sh), deviation documented in PLAN.md/CHECKS.md — honest, not a violation. ACCEPTANCE: M1+M9 met by real output; M2-M8 open. No misquotes.

## 2026-12-10 — increment: scripts/checks/m2.sh (ACCEPTANCE M2 check, PLAN Phase 0)
- TDD: wrote `scripts/test_m2.sh` FIRST; red on old code: "test_m2.sh: FAIL:
  scripts/checks/m2.sh does not exist" EXIT=1. After implementing: "test_m2.sh: PASS — m2.sh
  fails on the real (blank) repo frame and passes only on a non-blank frame matching its
  reference" EXIT=0. Can-fail proven on real content: sandbox fake CLI with a blank 64x32 P6 →
  exit 1 + "blank"; non-blank frame with a mismatching reference → exit 1; non-blank frame
  byte-matching its reference → exit 0 + PASS (sandbox fake git repo, fake chip8-cli).
- Real runs: `sh scripts/checks/m2.sh` → "m2.sh: FAIL: frame is blank (0 non-zero pixel bytes) —
  the IBM logo did not render" EXIT=1 (honest baseline: step() decodes 00E0/0000 only, so the IBM
  ROM renders nothing; no reference exists yet — recorded only in Phase 3 M2 against the
  Timendus documented screen, never our own output). `sh scripts/checks/run.sh` → "M1: PASS" /
  "M2: FAIL" + "M2: known-open — not yet met, does not block" / "run.sh: OK — 2 check(s) run, no
  unlisted failure" EXIT=0 (M2 added to known-open.txt). `./verify.sh` tail →
  "evidence.sh: cls-frame: PASS (matched 6157 bytes, evidence.min=6157)" / "verify.sh: OK —
  build, tests, fmt and clippy all passed" EXIT=0.
- Learnings: P6 header is 13 bytes ("P6\n64 32\n255\n"), so the payload starts at byte 14
  (`tail -c +14`) — evidence.sh's 6157 = 6144 + 13 confirms it. The sandbox fake CLI must write
  its frame deterministically from a payload file, not an env var, because m2.sh invokes it
  without the test's environment. No ARCHITECTURE.md boundary change: m2.sh only shells out to
  the CLI and the evidence dir, like m1.sh. CHECKS.md gets a checks-m2 bullet keyed to the
  passing test script (m2.sh itself cannot pass until Phase 3 M2).
- [qa] QA-PASS 2026-12-10 (increment: scripts/checks/m2.sh, commit 3b0321d) | ./verify.sh -> "evidence.sh: cls-frame: PASS (matched 6157 bytes)" / "verify.sh: OK — build, tests, fmt and clippy all passed" EXIT=0; git status clean. | sh scripts/checks/m2.sh -> "m2.sh: FAIL: frame is blank (0 non-zero pixel bytes) — the IBM logo did not render" EXIT=1 — matches NOTES verbatim; real frame confirmed: CLI exits 0, header "P6\n64 32\n255\n", payload 6144 bytes, 0 non-zero bytes; viewed via openloop png -> fully black 64x32 image, so M2 is honestly NOT met and correctly listed in known-open.txt (M2) with run.sh -> "M2: known-open — not yet met, does not block" EXIT=0. | sh scripts/test_m2.sh -> "PASS — m2.sh fails on the real (blank) repo frame and passes only on a non-blank frame matching its reference" EXIT=0; I read m2.sh and test_m2.sh: the check gates on header/payload/non-blank/reference-match and the test builds sandbox fake CLI/git repos asserting exact PASS/FAIL values — can-pass and can-fail are real, not vacuous. | ACCEPTANCE.md: M1 and M9 met by real output (as prior QA confirmed); M2-M8 open, M2 correctly gated. CHECKS.md checks-m2 bullet present. Goal met: the increment's goal was the M2 check (honest FAIL baseline), not M2 itself, and the check measures M2 truthfully. No misquotes found.
