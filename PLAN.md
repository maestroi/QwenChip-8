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

## Top priority — the MVP path: TUI + scripted input so both games play (lead run 2026-12-10, sixth pass)

Group A is DONE and the m2/m3/m4/m7 check scripts are WIRED — do NOT reopen CPU opcode
work or re-wire check scripts that exist. Ground truth measured once today (each command
run once): `./verify.sh` exit 0 ("== PASS: format, build, tests, clippy, evidence
ratchet"); `sh scripts/evidence.sh` exit 0 ("OK: pixel-match 93.55% >= evidence.min
93.55%" — M7 ratchet holds); `sh scripts/checks/m2.sh` → "OK: m2 chip8-logo exact match —
overlap 520, extra 0, missed 0 (ours 520 / ref 520)"; `sh scripts/checks/m3.sh` → "OK: m3
exact match — overlap 230, extra 0, missed 0 (ours 230 / ref 230)"; `sh scripts/checks/m4.sh`
→ "OK: m4 corax+ exact match — overlap 563, extra 0, missed 0 (ours 563 / ref 563)";
`sh scripts/checks/m7.sh` → "OK: m7 — ratchet holds at 93.55 and fails when the floor is
raised past the measured value". Game state re-measured: `br8kout.ch8` 30 frames = 205
lit px, `danm8ku.ch8` 30 frames = 152 lit px (C1's stale "fully blank" note stays dead —
diagnose danm8ku from the 152-px frame). flags compare cannot run (`tests/refs/flags.png`
not committed). The loop's remaining check failures (m5-br8kout, m6-danm8ku) are
MECHANICAL: `scripts/checks/m5.sh`, `m6.sh` and `tests/keys/` do not exist — not emulator
faults; the existing B3/C1/C2 items cover them, so no new increments were added.
Order of attack: (1) MVP path — WS7 scripted input → WS6a/WS6b TUI → WS9 walkthrough →
B1 keys → B2/B3 + m5.sh → a human plays br8kout → C1 danm8ku → C2 + m6.sh → a human plays
danm8ku; (2) the two Phase 2 items (m1.sh, evidence naming) are small and non-blocking and
stay where they are; (3) then conformance (flags-ref + D1/D3/D4–D6) and polish — the
flags-ref commit and the two Group A UX verification items (re-check, UX 2/2) moved below
the MVP path this pass (MVP-first ruling applies to verification work too).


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


(Group A is COMPLETE — lead 2026-12-10: A6a–A9c and A10a all landed and are
[x]/archived; ibm-logo and corax+ match their upstream references EXACTLY under
point-sampled reduction, and `scripts/checks/m2.sh`/`m3.sh`/`m4.sh`/`m7.sh` exist and pass
(lead sixth pass, measured once: 520/520, 230/230, 563/563, ratchet 93.55 holds). The old
notes "unimplemented opcodes are the root cause of all failing checks" and "m2–m7 loop
checks fail only because `scripts/checks/*.sh` do not exist" are both stale: only the
m5-br8kout / m6-danm8ku loop checks still fail, mechanically — `scripts/checks/m5.sh`,
`m6.sh` and `tests/keys/` do not exist; the MVP path below is the fix.)

### Group A — the opcodes the test ROMs need (IBM logo is the first real program)


(The two Group A UX verification items — the `--help` re-check and the upstream-reference
shape comparison (2/2) — moved below the MVP path, lead sixth pass: the MVP-first ruling
applies to verification work too. They now sit in Phase 4. The flags reference commit also
moved below the MVP path — it only unblocks D3, which is conformance work behind MVP.)

- [x] [ux] WS9 skeleton walkthrough: a tester runs `--tui roms/1-chip8-logo.ch8` in a real
  terminal over SSH, presses Esc, and reports whether the terminal is restored and what was
  drawn; report pasted into NOTES.md.
  (Done 2026-12-10: pty walkthrough — start+wait+Esc rc 0 (19/75/62 frames ≈ 60 Hz), logo
  animates 82→241→383→520 lit px then stable at 520 (deterministic first frame), 'a' key
  changes nothing (B1 pending, expected), Esc → prog-rc=0 and stty before/after
  RESTORED-IDENTICAL. Defect found: frames print back-to-back with no clear/home, so the
  terminal scrolls/duplicates instead of redrawing in place — fix item added below;
  transcript+measurements in .git/openloop-evidence/ws9-*. See NOTES.md.)
- [x] fix: [cli] TUI redraw in place: `tui.rs` `run()` must emit ANSI clear+home (`\x1b[2J\x1b[H`)
  before each frame so the 64x32 screen redraws in place instead of scrolling (measured 2026-12-10
  WS9: run3 printed 59 identical frames back-to-back with zero cursor control in the pty
  transcript — a real user sees the logo scroll/duplicate, never a stable screen). Verify:
  `(sleep 2; printf '\033') | timeout 10 script -qec "./target/debug/chip8-cli --tui roms/1-chip8-logo.ch8" /dev/null > /tmp/opencode/tui-fix.txt; echo rc=$?`
  → rc 0, `grep -c $'\033\[2J' /tmp/opencode/tui-fix.txt` ≈ frame count, and the last 16 lines
  are the stable 520-px logo. (Note: `tests/tui.rs` asserts escape-free frames from `render()` —
  keep the escape in `run()`, not `render()`.)
  (Done 2026-12-10: `run()` now writes `"\x1b[2J\x1b[H{}"` per frame in
  `tui.rs`; `render()` untouched, escape-free. TDD: `chip8-cli/tests/tui_redraw.rs`
  written FIRST — red "0 passed; 1 failed" ("--tui must emit ANSI clear+home …;
  output had none") → green "1 passed; 0 failed"; `tests/tui.rs` strips the
  frame-1 prefix before its exact-frame assert. pty: `(sleep 2; printf '\033') |
  timeout 10 script -qec "./target/debug/chip8-cli --tui roms/1-chip8-logo.ch8"
  /dev/null > /tmp/opencode/tui-fix.txt` → rc 0, 124 clear+home sequences
  (~60 Hz), last two frames identical, final frame = stable logo (351 half-block
  chars = 520 lit px). Transcript .git/openloop-evidence/tui-fix.txt.
  `./verify.sh` rc 0, 32 ok suites. See NOTES.md.)
- [x] [ux] re-check: after the TUI redraw fix, repeat the WS9 walkthrough — start, wait, press a
  key, wait, Esc; the pty transcript must show the clear/home sequence per frame (no scrolling),
  Esc rc 0, and stty before/after RESTORED-IDENTICAL; paste the real outputs into NOTES.md.
  (Done 2026-12-10: pty run with 'a' + 'd' presses → rc 0, 2496 lines = 156 frames,
  `grep -c $'\033\[2J'` = 156 = clear+home on every frame (no scrolling); frames from
  index 3 on identical incl. after both presses (keys inert — B1 pending, expected);
  final frame 351 lit chars = 520-px logo, ~60 Hz. Esc run: prog-rc=0, stty before/after
  RESTORED-IDENTICAL. Milestones: M1/M2/M3/M7 met (verify.sh PASS, screenshot 520 white px,
  m2.sh exact 520/520, ratchet 93.55 holds); M4 cannot tell; M5/M6 not met. No new defect.
  Evidence .git/openloop-evidence/ws9re-*.txt. See NOTES.md.)

## Phase 2 — Milestone checks early (progress measured, not claimed)

One small check script per ACCEPTANCE.md milestone. Each is `scripts/checks/mN.sh`: runs the
acceptance command, asserts the criterion, prints PASS/FAIL. (Lead 2026-12-10 sixth pass:
m2/m3/m4/m7 are DONE and pass — archived; the two items below are small and non-blocking,
they stay here; m1/m5/m6 were the last unwired loop checks — m5/m6 live in B3/C2 because
they need scripted input and a working TUI first.)

- [x] [check] M1 check: `scripts/checks/m1.sh` — `cargo build --workspace` and
  `./verify.sh` both exit 0 ("PASS: format, build, tests, clippy"). Verify: `sh scripts/checks/m1.sh`.
  (Done 2026-12-10: `scripts/checks/m1.sh` — build + verify.sh both exit 0 + the
  "== PASS" line grep; writes `.git/openloop-evidence/{m1.build.txt,m1.verify.txt,m1.txt}`.
  `sh scripts/checks/m1.sh` exit 0: "OK: m1 — cargo build --workspace and ./verify.sh both
  exit 0"; verify log: 32 "test result: ok", 0 FAILED, "== PASS: format, build, tests,
  clippy, evidence ratchet" + "OK: pixel-match 93.55% >= evidence.min 93.55%". Fail-proof:
  clone with a deliberately broken `chip8-core/src/lib.rs` → "FAIL: cargo build --workspace
  exited nonzero" exit 1. See NOTES.md.)
- [x] [check] Evidence naming (lead ruling 2026-12-10): every `scripts/checks/mN.sh` writes
  `.git/openloop-evidence/mN.ppm` (+ `mN.ref.ppm` when a reference exists, `mN.txt` for the
  text report) per LESSONS.md; `scripts/evidence.sh` keeps GOAL.md's `frame.ppm` /
  `evidence.txt` (GOAL.md outranks LESSONS.md). Verify: `sh scripts/checks/m2.sh` then
  `ls "$(git rev-parse --git-dir)/openloop-evidence/"`; paste output.
  (Done 2026-12-10: m2/m3/m4 now write `mN.ref.ppm` (64x32 grayscale P6, point-sampled
  reduce) and derive `mN.ref.txt` luminance from it — cmp IDENTICAL vs the old direct
  extraction, so the compares are unchanged. m1/m7 have no frame → no .ppm (M1 item's
  note stands); evidence.sh untouched. `sh scripts/checks/m2.sh` → "OK: m2 chip8-logo
  exact match — overlap 520, extra 0, missed 0 (ours 520 / ref 520)" rc 0; ls shows
  m2/m3/m4 .ppm+.ref.ppm+.txt. Fail-proof: `m2.sh tests/refs/corax+.png` → FAIL rc 1.
  m3 230/230, m4 563/563, `./verify.sh` rc 0, 32 ok suites. See NOTES.md.)

## Phase 3 — MVP: real programs run; the user can actually play both games

(Group A is DONE — measured exact matches on ibm-logo and corax+ today; the MVP path below
is now the critical route. WS7/WS6a/WS6b sit above in Phase 1 as its prerequisites.)

### Group B — Br8kout plays (M5)

- [x] [cli] B1 TUI key mapping 1/2 — mapping fn: add `fn key_to_chip8(b: u8) -> Option<u8>`
  to `chip8-cli/src/tui.rs` implementing the QWERTY→VIP grid already decided in NOTES.md
  (1234→123C, QWER→456D, ASDF→789E, ZXCV→A0BF; ESC and all other bytes → None), plus an
  inline `#[cfg(test)]` unit test in the same file covering the full grid incl. 'a'→7 and
  'd'→9 (Br8kout paddles per `roms/LICENSES.md`). No behavior change yet; `./verify.sh`
  must be green with the new test passing.
- [x] [cli] B1 TUI key mapping 2/2 — wire into the run loop: in `run()` of
  `chip8-cli/src/tui.rs`, map each byte from `rx.try_iter()` through `key_to_chip8` and
  apply `machine.set_key(k, true)`, auto-releasing a held key after a fixed hold-frame
  count so the indicator clears (catches stuck keys, per NOTES handoff); Esc stays
  reserved for exit. Same increment: add the pty integration test
  `chip8-cli/tests/tui_keys.rs` against `roms/6-keypad.ch8` (baseline run vs single 'z'
  tap: screen changes, indicator clears after hold-timeout) so the test and its fix land
  together and `./verify.sh` stays green.
  (Done 2026-12-10: `run()` maps every stdin byte via `key_to_chip8` -> `set_key(k,true)`
  with per-key hold counters auto-releasing after `KEY_HOLD_FRAMES=30` frames (stuck-key
  guard; terminal auto-repeat keeps held keys held); Esc still exits. TDD: new
  `chip8-cli/tests/tui_keys.rs` FIRST — red on old code ("the 'z' tap never changed the
  screen…", FAILED 0/1) → green (1 passed) after wiring; measured 6-keypad behaviour:
  wait screen oscillates 231/235 lit chars, hold stops it, RELEASE advances to a stable
  key-matrix screen (106 chars) — so "ends on new stable frame" proves release (the
  handoff's "released == baseline" is stale). pty br8kout proof: all pre-press frames
  (0–120) in the no-press baseline set, first new frame index 125 = the press (~2 s);
  evidence `.git/openloop-evidence/b1-keys.txt`. `./verify.sh` rc 0, 36 ok suites.)
- [x] [core] B2 deterministic frame loop: one frame = one `tick()` (60 Hz timers) + a fixed
  number of `run_cycles` tuned toward GOAL's ~500–700 IPS; document the chosen value.
  Verify: unit test that N frames execute a predictable cycle count.
  (2026-12-10: chosen value = `CYCLES_PER_FRAME=10` → 10 × 60 Hz = 600 IPS, already
  inside GOAL's window; made deterministic/observable via new `Machine::cycles()`
  counter incremented per executed opcode in `run_cycles` (FX0A blocks it, ticks keep
  running). TDD: `chip8-core/tests/b2.rs` FIRST → red (`no method named cycles`,
  E0599) → green 3 passed. `./verify.sh` rc 0, "== PASS: format, build, tests, clippy,
  evidence ratchet" + "OK: pixel-match 93.55%"; 37 ok suites. Evidence in NOTES.md.)
- [x] [core] B3a-1 fix the false direction citations (NO swap — NOTES.md 2026-12-10 handoff
  refutes this line's premise: measured headless on br8kout.ch8, key 7 moves the paddle
  LEFT (30→26→…→2→wrap) and 9 RIGHT (30→34→…→62→wrap), so `key_to_chip8`'s 'a'→7/'d'→9 is
  CORRECT and swapping would break "'a' moves left"): in `chip8-cli/src/tui.rs` (comment at
  line ~26), `chip8-cli/tests/key_map.rs` (doc comment lines 2-5) and `TOOLS.md` (lines
  100-101), replace each claim attributing the direction to `roms/LICENSES.md` with the
  measured ground truth (7=left, 9=right; 'a'=left, 'd'=right; A/D hex do nothing in this
  ROM). Comment-only change; `./verify.sh` rc=0, 0 FAILED.
  (Done 2026-12-10: no swap — the handoff's measurements refute the swap premise. TDD: new
  `chip8-cli/tests/paddle_direction.rs` doc-pin written FIRST → red on old code ("must state
  the measured direction 7=left … none found", FAILED 0/1) → green after the three comment
  fixes (1 passed). `./verify.sh` rc=0, 38 ok suites, 0 FAILED, "== PASS: format, build,
  tests, clippy, evidence ratchet" + "OK: pixel-match 93.55%". No CHECKS.md bullet (test,
  not script). See NOTES.md.)
- [x] [core] B3a-2 add `chip8-cli/tests/paddle_direction.rs` (behavior already correct, so
  both tests pass immediately — no red step, after B3a-1): (a) behavioral test — map 'a' and
  'd' via `key_to_chip8`, tap through the headless path (press frame 100, release frame 110,
  run to 140 per NOTES.md measurement), assert the paddle occupies x=22-27 for 'a' and
  x=38-43 for 'd' vs baseline x=30-35 (RGB-triple parse: toks[4:], 3 vals/px); (b) doc-pin
  test asserting the `chip8-cli/src/tui.rs` comment carries the measured-direction marker
  (7=left/9=right). `./verify.sh` rc=0, 0 FAILED; mark B3a done in PLAN with the refutation
  note.
  (Done 2026-12-10: behavioral test added to the existing file (doc-pin from B3a-1 kept) —
  maps 'a'→7/'d'→9 via `key_to_chip8`, taps through headless `--input` (press f100, release
  f110, 140 frames) on br8kout.ch8, asserts row-30 lit x exactly 22-27 ('a'/LEFT) and 38-43
  ('d'/RIGHT) vs baseline 30-35; values re-measured before writing (match the handoff).
  Non-vacuous: wrong expected range 25-30 → FAILED showing left [22..27], restored →
  "2 passed; 0 failed". `./verify.sh` rc=0, 38 ok suites, 0 FAILED, "== PASS: format, build,
  tests, clippy, evidence ratchet". B3a fully done — no swap, refutation note stands on
  B3a-1. See NOTES.md.)
- [x] [core] B3b scripted paddle input + m5 check: create `tests/keys/br8kout.txt` (WS7
  syntax, pressing 'a'/'d' between frames, matching the fixed mapping) and
  `scripts/checks/m5.sh` — two headless `roms/br8kout.ch8` runs with the keys file plus a
  no-keys baseline; assert the paddle region differs from baseline (alive-check per
  GOAL.md) and that the 'a' vs 'd' runs diverge in the correct direction; add the CHECKS.md
  bullet for the evidence ratchet; plus a printed prompt for the human `--tui`
  confirmation. Verify: `sh scripts/checks/m5.sh` prints PASS; paste output.
  (Done 2026-12-10: `tests/keys/br8kout.txt` (hex 7@100-110 = 'a' LEFT, 9@120-130 = 'd'
  RIGHT) + `scripts/checks/m5.sh` — 3 headless 140-frame runs (baseline / key-7 lines /
  key-9 lines derived from the committed file), asserts exact measured row-30 paddle ranges
  30-35 / 22-27 / 42-47 + GOAL alive-check (cmp keyed vs base frames) + strict direction;
  `$1` overrides the keys file for fail-proof. `sh scripts/checks/m5.sh` rc 0: "OK: m5
  br8kout paddle responds to scripted input — 'a'(7) LEFT to x 22-27, 'd'(9) RIGHT to x
  42-47 vs baseline [30-35]; alive-check passed" + human TUI prompt. Fail-proof: 1-frame-tap
  keys file → 3 FAIL lines rc 1. CHECKS.md m5 bullet updated. `./verify.sh` rc 0, 38 ok
  suites, 0 FAILED, ratchet 93.55 holds. No source change → no TDD red step (data + script
  only). See NOTES.md.)
- [ ] [ux] UX after Group B: a tester plays Br8kout with `cargo run -p chip8-cli -- --tui
  roms/br8kout.ch8` over SSH: title screen, a key starts play, paddle slides with A/D, ball
  bounces, bricks disappear, score changes, Esc restores the terminal; report pasted in.

### Group C — Danm8ku plays (M6)

- [ ] [core] C1 diagnose Danm8ku's partial render: run it headless, find what still stops
  the title/gameplay, fix it (one opcode or behaviour per increment; repeat only if more
  than one gap). Observed 2026-12-10 (sixth pass, re-measured): `--frames 30` renders
  152 lit px — the old "0 lit px, fully blank" note is STALE (Group A landed since); the
  screen is partial, not blank, so diagnose from the rendered frame, not from a blank-frame
  assumption. Verify: unit test for the fixed behaviour + headless run showing more of the
  title.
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
- [ ] [check] Commit the upstream reference screen flags (moved below the MVP path, lead
  sixth pass — it only unblocks D3, conformance work behind MVP; same upstream-only rule as
  the ibm-logo item): Timendus suite `pictures/flags`, GPL-3.0, licence note per GOAL.md —
  as `tests/refs/flags.png`. Verify: `ls tests/refs/`; paste output.
- [ ] [core] D3 flags (4) passes: with the D1 defaults, `4-flags.ch8` shows its documented
  pass screen; adjust defaults only if the games in `roms/` break (they win over the flags
  ROM's preference). BLOCKED until `tests/refs/flags.png` is committed (the item above —
  moved below the MVP path) — then extend `m4.sh` with the flags compare. Verify: `m4.sh`
  reports flags PASS.
  (D2 corax+ is deleted as a duplicate: measured EXACT — ours 563 / ref 563, extra 0,
  missed 0 vs the point-sampled upstream reference; `scripts/checks/m4.sh` exists and
  passes — lead sixth pass, measured once today.)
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
  (The m2/m3/m4 strengthening item is deleted as a duplicate: m3/m4 assert exact
  reference matches (scripts wired and passing), m2's strengthened ratchet is done.)
- [ ] [ux] re-check (moved from Phase 1, lead sixth pass — verification behind MVP): after
  the `--help` fix, re-run the UX sequence — `--help` shows usage
  rc=0; the 10-frame `2-ibm-logo.ch8` screenshot is still rc 0 / P3 and the reading is
  unchanged (IBM logo, no text line).
- [ ] [ux] UX after Group A (2/2) (moved from Phase 1, lead sixth pass — verification
  behind MVP): compare the screenshot reading with the upstream reference:
  reduce `tests/refs/ibm-logo.png` with `convert -filter point -resize 64x32!` to a small PNG
  (never read the 768x384 original — keep context small), open it with the read tool, and
  confirm the logo blocks match the 1/2 screenshot shape-for-shape; paste the final UX report
  (what was seen, that it matches the upstream-documented output, no text line) into NOTES.md.
  No source change; `./verify.sh` must exit 0.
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
