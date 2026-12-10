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

(The two Group A UX verification items — the `--help` re-check and the upstream-reference
shape comparison (2/2) — moved below the MVP path, lead sixth pass: the MVP-first ruling
applies to verification work too. They now sit in Phase 4. The flags reference commit also
moved below the MVP path — it only unblocks D3, which is conformance work behind MVP.)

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
- [x] [cli] WS7 scripted input stub: `--input keys.txt` in headless mode — lines
  `<frame> <key> <press|release>` applied via `Machine::set_key` before that frame.
  Verify: a run with a keys file that presses a key exits 0 (diff check comes with M5).
  (Done 2026-12-10: `--input` arm in main.rs; `headless::parse_keys_file` +
  `KeyEvent` in headless.rs (hex key 0-F, blank/# lines skipped, errors name the
  line); events applied via `set_key` before frame f (0-based). TDD:
  `chip8-cli/tests/scripted_input.rs` written FIRST — red "0 passed; 2 failed"
  (old code: "unexpected extra argument" exit 1) → green "2 passed; 0 failed".
  FX0A-polling ROM + keys file "0 1 press": blank run vs press run DIFFER (byte
  404), key 2 run differs from key 1 run; both rc 0. `./verify.sh` exit 0,
  29 ok suites. See NOTES.md.)
- [x] [cli] WS6a TUI rendering: `chip8-cli/src/tui.rs` — `--tui` renders the framebuffer as
  unicode half-block lines (` `/`▄`/`▀`/`█`) to stdout, one frame per tick. Verify: run
  `--tui` in a real terminal, the frame renders; paste the transcript.
  (Done 2026-12-10: `tui.rs` `render()`+`run()` (~16 ms/tick), `--tui` arm in main.rs
  (no --frames/--screenshot needed). TDD: `chip8-cli/tests/tui.rs` FIRST — red "0 passed;
  1 failed" ("--tui must render 16 half-block lines, got None": old code died "missing
  --frames N") → green "1 passed; 0 failed"; asserts the exact 16-line frame for a
  spec-derived 0xFF sprite row at (1,2) = ' '+8×'▀'+55×' ' on line 1, rest blank.
  Real terminal: `script -qec` pty run of br8kout rendered 412 half-block lines (~60
  frames, CRLF); piped logo run rc 124 = timeout kill (Esc exit is WS6b). Transcript in
  .git/openloop-evidence/tui-frame1.txt. `./verify.sh` rc 0, 30 ok suites.)
- [x] [cli] WS6b TUI raw mode and clean exit: raw terminal via `stty` subprocess in `tui.rs`
  (std-only, no crates), Esc exits cleanly and restores the terminal. Verify: run in a real
  terminal, Esc restores the prompt; paste the transcript.
  (Done 2026-12-10: `save_term_settings` (`stty -g`) + `enter_raw_mode` (`-icanon -echo
  min 1 time 0`) + stdin reader thread + `restore_term_settings` in `tui.rs`; Esc (0x1B)
  exits, every exit path restores, non-tty stdin degrades silently. TDD:
  `chip8-cli/tests/tui_exit.rs` FIRST — red "0 passed; 1 failed" ("still running after 3s";
  first attempt was compile error E0382, restructured via `child.id()`+`kill`) → green
  "1 passed; 0 failed" (0.02s). pty: `(sleep 0.5; printf '\033') | timeout 10 script -qec
  "./target/debug/chip8-cli --tui roms/1-chip8-logo.ch8" /dev/null` → rc 0, 496 lines =
  31 frames, first frame "            ▄▄▄▄▄ ▄"; `stty -g` before/after inside one pty →
  byte-identical (RESTORED-IDENTICAL), prog-rc=0. Transcript
  .git/openloop-evidence/ws6b-esc.txt. `./verify.sh` rc 0, 31 ok suites. See NOTES.md.)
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
