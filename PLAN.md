# PLAN.md — CHIP-8 emulator (qwenchip-8)

Order of attack: **devops first → walking skeleton (every module, end to end) → milestone
checks built early (measured, not claimed) → MVP (real games playable in the TUI) →
deepen correctness/completeness milestone by milestone → polish and exact conformance last.**

Rules for every increment below:
- One focused change a small model can finish in ~10 minutes: one file, or one failing
  test that the change fixes. Never a whole subsystem.
- Done = a real command was run and its actual output pasted into NOTES.md (GOAL.md
  evidence rule). A colour count alone proves nothing; wherever a reference exists,
  compare against it and ratchet the match.
- `./verify.sh` stays green from M1 on. No `unsafe`, no external emulation crates,
  std-only, nothing built committed. Non-goals stay non-goals: no sound output (beep
  flag only), no quirks-ROM chase, no SUPER-CHIP, no GUI, no debugger UI.
- `evidence.min` is a ratchet: raise it, never lower it.

## Top priority — wire the checks that already pass, then the MVP path (lead run 2026-12-10, fifth pass)

Group A is DONE — do NOT reopen CPU opcode work: A6a–A9c, A10a all landed and archived
(PLAN-archive.md). Wiring is DONE — do NOT re-wire `frame()`→`run_cycles` (WS-WIRE2
archived). Ground truth measured once today (each command run once, outputs in
CHECKS.md): `sh scripts/evidence.sh` exit 0 ("OK: pixel-match 93.55% >= evidence.min
87.74%" — M7 ratchet holds). `2-ibm-logo.ch8` 10 frames vs `tests/refs/ibm-logo.png`
(point-sampled): ours 230 / ref 230, overlap 230, extra 0, missed 0 — EXACT (M3 met by
measurement). `3-corax+.ch8` 60 frames vs `tests/refs/corax+.png`: ours 563 / ref 563,
overlap 563, extra 0, missed 0 — EXACT (the old "ref 732 / missed 169 / partial" was
the same interpolating-reduce artifact A10a fixed for ibm-logo; with `-filter point`
corax+ matches too — D2's opcode work is done, only the m4.sh script is missing).
`br8kout.ch8` 30 frames = 205 lit px; `danm8ku.ch8` 30 frames = 152 lit px (was 0 —
C1's "fully blank" observation is stale, it renders partially now); `1-chip8-logo.ch8`
exit 0, P3, 520 lit px (WEAK criterion — no reference committed for this ROM). flags
compare cannot run (`tests/refs/flags.png` not committed). The loop's m2–m7 check
failures are MECHANICAL: `scripts/checks/*.sh` and `tests/keys/` do not exist — not
emulator faults. Order of attack: (1) wire `scripts/checks/m3.sh`/`m4.sh` (both encode
compares that pass TODAY) + `m7.sh`/`m2.sh`; (2) MVP path: WS7 scripted input → WS6a/WS6b
TUI → B1 keys → B3/m5.sh → a human plays br8kout → C1 danm8ku → m6.sh → a human plays
danm8ku; (3) conformance (D1/D3/D4–D6) and polish last.


## Phase 0 — Devops near the start (so every later increment is measured)

(CI workflow + fresh-clone moved to Phase 5 by the lead ruling 2026-12-10: devops waits
behind the WS-WIRE gate and the MVP path — both had already failed before the workspace
existed.)


## Phase 1 — Walking skeleton: thinnest path through every module, input → what the user sees

Goal: `chip8-cli --frames N --screenshot out.ppm ROM` and `chip8-cli --tui ROM` run end to
end through Cargo.toml → core (lib/cpu/quirks/machine) → cli (main/tui/headless) → screen.
Headless is done and renders real ROMs; what remains here is the TUI frontend (WS6a/WS6b),
scripted input (WS7) and the check scripts — the MVP path. One module per increment.

(The WS1 bootstrap duplicate is removed — covered by WS1a [x] + WS1b; the old "ignore build
output" item is done: `.gitignore` already carries `/target/` and `*.ppm`, commit 8c10d0d.)


(Group A is COMPLETE — lead 2026-12-10 fifth pass: A6a–A9c and A10a all landed and are
[x]/archived; ibm-logo and corax+ now match their upstream references EXACTLY under
point-sampled reduction. The old note "unimplemented opcodes are the root cause of all
six failing checks" is stale: the m2–m7 loop checks now fail only because
`scripts/checks/*.sh` do not exist — see the top wiring increment.)

### Group A — the opcodes the test ROMs need (IBM logo is the first real program)

- [x] [core] A9c (1/3) load/store `FX55`: add the `op & 0x00FF == 0x55` arm to the
  decode in `chip8-core/src/cpu.rs` — ONE edit, patterned on the existing FX33 arm
  (checked_add + get_mut): store V0..=VX into memory I..I+X, then `i = i + x + 1`
  (the documented increment default: VIP behaviour; `load_store_inc` flag wiring is
  left to 3/3). Write `chip8-core/tests/a9c.rs` FIRST in the same increment (pattern:
  a9b.rs — `Machine::new(rom, Quirks::default())`, `run_cycles`, assert via
  `m.memory()`/`m.i()`/`m.v()`), red on the parent, green after the arm;
  `cargo test -q -p chip8-core --test a9c` and `./verify.sh` must exit 0.
  (Split from the failed single A9c increment — attempt 1 timed out on context, not a
  missing prerequisite; all semantics and ROM evidence are already in NOTES.md, so no
  investigation increment is needed.)
  (Done 2026-12-10: arm in cpu.rs + `chip8-core/tests/a9c.rs`, 4 tests; red→green;
  `cargo test -q -p chip8-core --test a9c` → "4 passed; 0 failed"; `./verify.sh` exit 0.)
- [x] [core] A9c (2/3) load/store `FX65`: add the `op & 0x00FF == 0x65` arm to the
  decode in `chip8-core/src/cpu.rs` — ONE edit: load memory I..I+X+1 into V0..=VX,
  then `i = i + x + 1` (same increment default; no quirk branch yet). Extend
  `chip8-core/tests/a9c.rs` with FX65 tests: load-back, an FX55→FX65 round-trip, and
  an FX33→FX65 read-back mirroring the corax+ `F633`/`F265` digit pattern verified in
  A9b; red→green within this increment, `./verify.sh` exit 0.
  (Done 2026-12-10: arm in cpu.rs + 4 new FX65 tests in `chip8-core/tests/a9c.rs`
  (8 total); red "FAILED. 5 passed; 3 failed" (sentinels left in place), green
  "ok. 8 passed; 0 failed"; `./verify.sh` exit 0, ratchet unchanged 87.74%; all 9
  ROMs exit 0; corax+ 60 frames extra 5→0. See NOTES.md.)
- [x] [core] A9c (3/3) `load_store_inc` quirk: in the two new cpu.rs arms, branch on
  `quirks.load_store_inc` so flag-ON leaves I unchanged instead of incrementing
  (quirks.rs doc grammar: "leave I unchanged instead of incrementing it"; default
  stays increment) — one edit in the decode; add quirk-on tests to
  `chip8-core/tests/a9c.rs` asserting I is unchanged after FX55 and FX65, red→green
  within this increment, `./verify.sh` exit 0. Per A9b NOTES, corax+ sites
  0x434/0x44A become reachable through `F265` here — do not chase 5-quirks.
   (Done 2026-12-10: both cpu.rs arms now guard the increment with
   `if !self.quirks().load_store_inc`; 3 new quirk tests in a9c.rs (11 total),
   red "FAILED. 9 passed; 2 failed" (I 1025 vs 1024) → green
   "ok. 11 passed; 0 failed"; `./verify.sh` exit 0, ratchet unchanged 87.74%;
   all 9 ROMs exit 0. See NOTES.md.)
- [x] [core] A10a IBM logo and pass text: with A1–A9 in, `2-ibm-logo.ch8` shows the logo
  and its documented text line (fix whatever A1–A9 missed). Observed 2026-12-10: logo
  glyphs render (ours 230 / ref 349, overlap 230, extra 0) but the text line is missing
  (119 ref px, rows 9–21) — likely FX29 (A9a). Verify:
  `cargo run -q -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/m3.ppm roms/2-ibm-logo.ch8`
  + binarized overlap compare vs `tests/refs/ibm-logo.png` (missed→0, extra stays 0);
  direct command until `scripts/checks/m3.sh` exists (Group A note).
  (Done 2026-12-10: NOTHING was missed by A1–A9 — the logo already renders EXACTLY.
  The "missing text line / 119 missed px" was a measurement artifact: `convert -resize
  64x32!` interpolates, smearing the crisp 12x reference (verified: every 12x12 block
  uniform, 2 colours, 33120 bright px / 144 = 230 true lit px) into 349 "on" px. Fixed
  `scripts/evidence.sh` to reduce with `-filter point`; the A10a compare now reports
  ours 230 / ref 230, overlap 230, extra 0, missed 0 — an exact match, and the upstream
  README documents no text line for this ROM (only 00E0/6XNN/ANNN/7XNN/DXYN + 1NNN).
  `./verify.sh` exit 0, ratchet now measures 93.55% (was 87.74% on the interpolated
  reference). See NOTES.md.)
- [x] [check] Wire the m3 ground-truth check that already passes (split from the wiring
  increment, lead 2026-12-10, fifth pass — the loop's m3 check fails only because this
  script does not exist, while the compare underneath passes today): create
  `scripts/checks/m3.sh` — headless 10 frames of `roms/2-ibm-logo.ch8` vs
  `tests/refs/ibm-logo.png` reduced with `-filter point -resize 64x32!`, luminance>=128
  binarized; assert overlap==230, extra==0, missed==0; write
  `.git/openloop-evidence/m3.ppm` + `m3.txt`. Reference is upstream-only — never capture
  a golden from our own output (LESSONS.md). Verify: `sh scripts/checks/m3.sh && echo OK`
  — exits 0; paste real output into NOTES.md.
  (Done 2026-12-10: `scripts/checks/m3.sh` created; `sh scripts/checks/m3.sh && echo OK` →
  "OK: m3 exact match — overlap 230, extra 0, missed 0 (ours 230 / ref 230)" exit 0;
  fail-proof with `tests/refs/corax+.png` → exit 1. See NOTES.md.)
- [x] [check] Wire the m4 ground-truth check that already passes (split from the wiring
  increment — same rule: the corax+ compare passes today, the script is missing): create
  `scripts/checks/m4.sh` — headless 60 frames of `roms/3-corax+.ch8` vs
  `tests/refs/corax+.png`, same point-sampled reduction; assert overlap==563, extra==0,
  missed==0; `m4.ppm` + `m4.txt`. The flags half of M4 stays out until
  `tests/refs/flags.png` is committed below. Reference is upstream-only — never capture a
  golden from our own output (LESSONS.md). Verify: `sh scripts/checks/m4.sh && echo OK` —
  exits 0; paste real output into NOTES.md.
  (Done 2026-12-10: `scripts/checks/m4.sh` created (m3.sh pattern, FRAMES=60,
  WANT_OVERLAP=563); `sh scripts/checks/m4.sh && echo OK` → "OK: m4 corax+ exact
  match — overlap 563, extra 0, missed 0 (ours 563 / ref 563)" + "OK", exit 0;
  fail-proof `sh scripts/checks/m4.sh tests/refs/ibm-logo.png` → exit 1 "FAIL:
  overlap 70 (want 563), extra 493 (want 0), missed 160 (want 0)"; re-ran correct
  check so evidence holds the passing state. `./verify.sh` exit 0. See NOTES.md.)
- [x] [check] Raise the evidence ratchet to the measured value (split from the wiring
  increment — one line, ratchet up only): raise `evidence.min` 87.74 → 93.55, the value
  A10a measured (`sh scripts/evidence.sh` reports 93.55% and compares the rounded
  percent, so the new floor holds). Verify: `sh scripts/evidence.sh && echo OK` prints OK
  at the raised floor and `./verify.sh` exits 0; paste real output into NOTES.md.
  (Done 2026-12-10: `evidence.min` 87.74 → 93.55; `sh scripts/evidence.sh && echo OK` →
  "OK: pixel-match 93.55% >= evidence.min 93.55%" + "OK" exit 0; fail-proof wrong
  reference `tests/refs/corax+.png` → "FAIL: pixel-match 71.04% < evidence.min 93.55%"
  exit 1, then correct check re-run; `./verify.sh` exit 0. See NOTES.md.)
- [x] [check] M7 check script: `scripts/checks/m7.sh` — `sh scripts/evidence.sh && echo
  OK` prints OK; then temporarily lower `evidence.min` and confirm the script FAILS (the
  ratchet is real), restore the value. Verify: `sh scripts/checks/m7.sh`; paste output.
  (Done 2026-12-10: `scripts/checks/m7.sh` created. Direction note: evidence.sh fails when
  pixel-match < min, so the fail proof RAISES the floor to 99.99, not lowers it.
  `sh scripts/checks/m7.sh && echo OK` → "OK: pixel-match 93.55% >= evidence.min 93.55%" +
  "OK" + "OK: m7 — ratchet holds at 93.55 and fails when the floor is raised past the
  measured value", exit 0; built-in fail proof produced "FAIL: pixel-match 93.55% <
  evidence.min 99.99%", floor restored to 93.55 (verified `cat evidence.min`); `./verify.sh`
  exit 0. See NOTES.md.)
- [x] [check] Commit the upstream 1-chip8-logo reference (split from the M2 check item —
  reference commits are their own increments, same upstream-only rule as the
  ibm-logo/corax+ refs): download verbatim from the Timendus suite (GPL-3.0, licence
  note per `tests/refs/README.md` — check the suite README/pictures listing for the
  exact file); if upstream has no such picture, record that finding in NOTES.md and the
  next increment uses its fallback. Verify: `ls tests/refs/`; paste output.
  (Done 2026-12-10: upstream picture is `pictures/chip-8-logo.png` (suite README links it
  for 1-chip8-logo.ch8); downloaded verbatim as `tests/refs/chip-8-logo.png` (sha256
  50ada4a8…d1f18d, 768x384 = 12x scale), README entry added. Sanity compare: our frame 10
  point-sampled vs it = AE 0 — EXACT match, so m2.sh gets a real pixel-match ratchet, no
  lit-px-floor fallback needed. `ls tests/refs/` output in NOTES.md.)
- [x] [check] M2 check script, strengthened (split from the original M2 item — was
  exit-0 + pixel count, weak, GOAL.md: a count alone is never proof):
  `scripts/checks/m2.sh` — headless run of `roms/1-chip8-logo.ch8` exits 0 with PPM
  magic AND a pixel-match ratchet against the reference committed by the increment
  above; if that increment recorded no upstream picture, fall back to a committed
  lit-px floor ratchet at the measured 520 plus an alive-check: frame 10 differs from
  frame 1 — never a bare count. Verify: `sh scripts/checks/m2.sh` exits 0; paste output.
  (Done 2026-12-10: upstream picture existed (prior increment), so the ratchet path —
  no lit-px fallback. `sh scripts/checks/m2.sh` exit 0: "OK: m2 chip8-logo exact match —
  overlap 520, extra 0, missed 0 (ours 520 / ref 520)". Fail-proof with
  `tests/refs/corax+.png`: "FAIL: overlap 147 (want 520), extra 373 (want 0),
  missed 416 (want 0)" exit 1. Output in NOTES.md.)
- [x] [ux] UX after Group A (1/2) — split from the failed UX increment (NOTES.md records the
  cause: the session blew its context cap, the increment was too big for one session — NOT a
  missing prerequisite, so no prerequisite items): generate the screenshot with
  `cargo run -q -p chip8-cli -- --frames 10 --screenshot /tmp/opencode/ibm-logo.ppm
  roms/2-ibm-logo.ch8` (assert exit 0 + P3 magic), convert it with `convert` to a small PNG
  (64x32), open that small image with the read tool, and confirm the IBM logo blocks are
  visibly drawn and there is NO text line (A10a: the upstream ROM has no text line — its own
  reference pixels prove it); paste the real command output and the reading into NOTES.md.
  No source change; `./verify.sh` must exit 0.
- [x] (Done 2026-12-10: screenshot rc 0 + P3, 13681 B; 2 colours 1818 black + 230 white;
  f5/f10/f60 byte-identical; 64x32 PNG read shows the IBM logo, no text line; verify.sh rc 0.)
- [x] fix: [cli] `--help` shows usage: `chip8-cli --help` (or `-h`) prints usage
  (`--frames N --screenshot out.ppm [--input keys.txt] ROM`, `--tui`) and exits 0; measured
  2026-12-10 UX run: it prints "chip8-cli: missing --frames N" and exits 1 (UX defect, no
  README yet either). Verify: `cargo run -q -p chip8-cli -- --help; echo rc=$?` -> usage
  text and rc=0.
  (Done 2026-12-10: `-h | --help` arm in `chip8-cli/src/main.rs` + `usage()`; new
  `chip8-cli/tests/help.rs` written FIRST, red "0 passed; 2 failed" (old code dies
  "missing --frames N" exit 1) → green "2 passed; 0 failed"; `cargo run -q -p chip8-cli
  -- --help; echo rc=$?` → usage text + rc=0; `./verify.sh` exit 0. See NOTES.md.)
- [ ] [ux] re-check: after the `--help` fix, re-run the UX sequence — `--help` shows usage
  rc=0; the 10-frame `2-ibm-logo.ch8` screenshot is still rc 0 / P3 and the reading is
  unchanged (IBM logo, no text line).
- [ ] [ux] UX after Group A (2/2) — compare the screenshot reading with the upstream reference:
  reduce `tests/refs/ibm-logo.png` with `convert -filter point -resize 64x32!` to a small PNG
  (never read the 768x384 original — keep context small), open it with the read tool, and
  confirm the logo blocks match the 1/2 screenshot shape-for-shape; paste the final UX report
  (what was seen, that it matches the upstream-documented output, no text line) into NOTES.md.
  No source change; `./verify.sh` must exit 0.

- [ ] [check] Commit the upstream reference screen flags (same upstream-only rule as the
  ibm-logo item): Timendus suite `pictures/flags`, GPL-3.0, licence note per GOAL.md — as
  `tests/refs/flags.png`. Verify: `ls tests/refs/`; paste output.
- [x] [devops] WS8 evidence v0 (GOAL.md: create before any feature work, and BEFORE the TUI
  so the ratchet exists from the first frames): `scripts/evidence.sh` runs the WS5 command on
  `roms/1-chip8-logo.ch8`, writes `.git/openloop-evidence/{frame.ppm,evidence.txt}`, and
  fails when the measured number is worse than `evidence.min`. Metric: pixel-match against
  the committed upstream reference `tests/refs/ibm-logo.png` (Timendus suite picture,
  GPL-3.0, license note per GOAL.md) as soon as it exists; pixel count only as a labelled
  stopgap until then (GOAL.md: a pixel/colour count alone is never proof). Create
  `evidence.min` with the measured value. Verify: `sh scripts/evidence.sh && echo OK` prints
  OK, and `./verify.sh` picks it up automatically (verify.sh already runs it when present);
  paste real output.
- [ ] [cli] WS7 scripted input stub: `--input keys.txt` in headless mode — lines
  `<frame> <key> <press|release>` applied via `Machine::set_key` before that frame.
  Verify: a run with a keys file that presses a key exits 0 (diff check comes with M5).
- [ ] [cli] WS6a TUI rendering: `chip8-cli/src/tui.rs` — `--tui` renders the framebuffer as
  unicode half-block lines (` `/`▄`/`▀`/`█`) to stdout, one frame per tick. Verify: run
  `--tui` in a real terminal, the frame renders; paste the transcript.
- [ ] [cli] WS6b TUI raw mode and clean exit: raw terminal via `stty` subprocess in `tui.rs`
  (std-only, no crates), Esc exits cleanly and restores the terminal. Verify: run in a real
  terminal, Esc restores the prompt; paste the transcript.
- [ ] [ux] WS9 skeleton walkthrough: a tester runs `--tui roms/1-chip8-logo.ch8` in a real
  terminal over SSH, presses Esc, and reports whether the terminal is restored and what was
  drawn; report pasted into NOTES.md.

## Phase 2 — Milestone checks early (progress measured, not claimed)

One small check script per ACCEPTANCE.md milestone. Each is `scripts/checks/mN.sh`: runs the
acceptance command, asserts the criterion, prints PASS/FAIL. (Lead 2026-12-10, fifth pass:
m2/m3/m4/m7 moved to the top unchecked list — their compares pass today, so they are wired
before anything else; m5/m6 merged into B3/C2 below because they need scripted input and a
working TUI first.)

- [ ] [check] M1 check: `scripts/checks/m1.sh` — `cargo build --workspace` and
  `./verify.sh` both exit 0 ("PASS: format, build, tests, clippy"). Verify: `sh scripts/checks/m1.sh`.
- [ ] [check] Evidence naming (lead ruling 2026-12-10): every `scripts/checks/mN.sh` writes
  `.git/openloop-evidence/mN.ppm` (+ `mN.ref.ppm` when a reference exists, `mN.txt` for the
  text report) per LESSONS.md; `scripts/evidence.sh` keeps GOAL.md's `frame.ppm` /
  `evidence.txt` (GOAL.md outranks LESSONS.md). Verify: `sh scripts/checks/m2.sh` then
  `ls "$(git rev-parse --git-dir)/openloop-evidence/"`; paste output.

## Phase 3 — MVP: real programs run; the user can actually play both games

(Group A is DONE — measured exact matches on ibm-logo and corax+ today; the MVP path below
is now the critical route. WS7/WS6a/WS6b sit above in Phase 1 as its prerequisites.)

### Group B — Br8kout plays (M5)

- [ ] [cli] B1 TUI key mapping: map terminal keys to the CHIP-8 0–F keypad (Br8kout paddle
  is A and D per `roms/LICENSES.md`), press/release via `set_key`, Esc reserved for exit.
  Verify: in `--tui`, a key visibly changes state; Esc restores the terminal.
- [ ] [core] B2 deterministic frame loop: one frame = one `tick()` (60 Hz timers) + a fixed
  number of `run_cycles` tuned toward GOAL's ~500–700 IPS; document the chosen value.
  Verify: unit test that N frames execute a predictable cycle count.
- [ ] [core] B3 scripted paddle input + m5 check: commit `tests/keys/br8kout.txt` (A/D
  press/release frames, WS7 syntax) and create `scripts/checks/m5.sh` — two headless
  `br8kout.ch8` runs with the keys file pressing A or D between frames; the paddle region
  must differ (alive-check per GOAL.md); plus a printed prompt for the human `--tui`
  confirmation. Verify: `sh scripts/checks/m5.sh` prints PASS; paste output.
- [ ] [ux] UX after Group B: a tester plays Br8kout with `cargo run -p chip8-cli -- --tui
  roms/br8kout.ch8` over SSH: title screen, a key starts play, paddle slides with A/D, ball
  bounces, bricks disappear, score changes, Esc restores the terminal; report pasted in.

### Group C — Danm8ku plays (M6)

- [ ] [core] C1 diagnose Danm8ku's partial render: run it headless, find what still stops
  the title/gameplay, fix it (one opcode or behaviour per increment; repeat only if more
  than one gap). Observed 2026-12-10 (fifth pass): `--frames 30` renders 152 lit px — the
  old "0 lit px, fully blank" note is STALE (Group A landed since); the screen is partial,
  not blank, so diagnose from the rendered frame, not from a blank-frame assumption.
  Verify: unit test for the fixed behaviour + headless run showing more of the title.
- [ ] [core] C2 scripted input for Danm8ku + m6 check: commit `tests/keys/danm8ku.txt`
  (start key + movement) and create `scripts/checks/m6.sh` — title frame non-blank, frame
  after a scripted key differs from the frame before it. Verify:
  `sh scripts/checks/m6.sh` prints PASS; paste output.
- [ ] [ux] UX after Group C: a tester plays Danm8ku with `--tui roms/danm8ku.ch8`: title,
  starts on a key press, ship moves and shoots, bullets appear; Esc restores the terminal;
  report pasted in NOTES.md.

MVP is reached when both games are playable in the TUI and `m5.sh`/`m6.sh` pass with real
pasted output.

## Phase 4 — Deepen correctness and completeness, milestone by milestone

- [ ] [core] D1 quirks defaults chosen and documented (GOAL constraint): settle
  shift / load-store increment / jump-with-offset / vF-reset / wrap-clip defaults to a
  baseline that makes `roms/` play correctly (start: standard, all off; change only with
  evidence); document in `quirks.rs` doc comments. Verify: re-run `m2.sh`, `m3.sh`,
  `m5.sh`, `m6.sh` — all still PASS.
- [ ] [docs] D1b README section for the quirks defaults: state the settled defaults and
  their rationale (P1 expands this into the full README). Verify: the section matches the
  `quirks.rs` doc comments; paste the section.
- [ ] [core] D3 flags (4) passes: with the D1 defaults, `4-flags.ch8` shows its documented
  pass screen; adjust defaults only if the games in `roms/` break (they win over the flags
  ROM's preference). BLOCKED until `tests/refs/flags.png` is committed (top unchecked list) —
  then extend `m4.sh` with the flags compare. Verify: `m4.sh` reports flags PASS.
  (D2 corax+ is deleted as a duplicate, lead 2026-12-10 fifth pass: measured EXACT today —
  ours 563 / ref 563, extra 0, missed 0 vs the point-sampled upstream reference; its only
  remaining work is the top wiring increment `scripts/checks/m4.sh`.)
- [ ] [core] D4 beep tracking: `7-beep.ch8` sets and clears the beep flag via `FX18`;
  flag only, no sound (GOAL non-goal). Verify: one unit test + headless run of `7-beep.ch8`.
- [ ] [core] D5 keypad ROM sanity (`6-keypad.ch8`, not required): key matrix polling works
  through `set_key`; one integration test. Verify: headless run with a keys file shows
  pressed-key output.
- [ ] [core] D6 timing measured: count executed instructions per wall-second in headless
  mode and tune the cycles-per-frame value into GOAL's ~500–700 IPS with ~60 Hz timers.
  Verify: paste the measured IPS numbers into NOTES.md.
- [ ] [check] Strengthen the weak checks — m5/m6 regions (moved below the MVP, lead
  2026-12-10): m5/m6 keep the alive-check but assert the documented screen regions. Verify:
  `sh scripts/checks/m5.sh` runs the region assertion (fails until M5); paste output.
  (The m2/m3/m4 strengthening item is deleted as a duplicate, fifth pass: m3/m4 assert exact
  reference matches in the top wiring increment, m2's strengthened ratchet is its own top item.)
- [ ] [ux] UX after Phase 4: a tester runs `--tui` on every required ROM (`1`–`4`,
  `br8kout`, `danm8ku`), reads the pass screens, plays both games again, and reports any
  visual or input anomaly; report pasted into NOTES.md.

## Phase 5 — Polish and exact conformance (last)

- [ ] [docs] P1 README: usage (`--tui`, `--frames N`, `--screenshot`, `--input`), the
  `keys.txt` syntax `<frame> <key> <press|release>` with an example, the quirks defaults
  and rationale, a pointer to `roms/LICENSES.md`, and references to the committed
  `tests/keys/br8kout.txt` / `tests/keys/danm8ku.txt` (P2 deleted as a duplicate of B3/C2,
  fifth pass — those items commit the key scripts and m5/m6 use them). Verify: README
  commands actually run.
- [ ] [devops] CI workflow (moved behind the WS-WIRE gate and the MVP path, lead 2026-12-10 —
  it failed twice before the workspace existed): add `.github/workflows/ci.yml` (checkout →
  `./verify.sh`: fmt, build, test, clippy, evidence ratchet). `./verify.sh` has been green
  since WS1a; record the real run in NOTES.md.
- [ ] [devops] fresh-clone script (moved with CI; P4 below needs it): add
  `scripts/fresh-clone.sh` (clone the repo into a temp dir, run `./verify.sh` there,
  propagate its exit code). Verify: run `sh scripts/fresh-clone.sh`; its output is pasted in
  NOTES.md.
- [ ] [devops] P3 final ratchet and clean gate: raise `evidence.min` to the final measured
  value; `./verify.sh` fully green including the evidence ratchet. Verify: paste the full
  `./verify.sh` output.
- [ ] [check] P4 acceptance sweep: run `scripts/checks/m1.sh` … `m7.sh` and
  `sh scripts/fresh-clone.sh` (build from a fresh clone, version 0.1.0) and paste every
  real output into NOTES.md; confirm `git status` shows no committed build output.
- [ ] [ux] P5 final walkthrough: a tester plays both games over SSH end to end (start,
  play, score, Esc restore), confirms the test ROMs show their documented pass screens, and
  signs off; report pasted into NOTES.md. The goal is met only when this report and the
  P4 outputs are in NOTES.md.
