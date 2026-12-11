# CHECKS.md — ground-truth checks and their current status

One bullet per ground-truth check that passes right now, tagged with the
milestone it proves, so regressions can be found automatically. Exit 0 = pass.

- **skeleton**: `cargo build --workspace && ./target/debug/chip8-cli --frames 30 --screenshot /tmp/opencode/skeleton.ppm roms/1-chip8-logo.ch8 && test "$(stat -c %s /tmp/opencode/skeleton.ppm)" -eq 6157 && sh scripts/evidence.sh` (Phase 0; 2026-12-11; exact P6 size 6157 = 13-byte header + 64*32*3; evidence.sh also rejects a solid-blank frame; seen to fail on a missing ROM: exit 1)
- **tui-pty**: `cargo test -p chip8-cli --test tui_pty` (Phase 0/M6 frontend; 2026-12-11; runs the real binary under a python3 pty: `--tui roms/br8kout.ch8`, sends 'a'/'d'/Esc, asserts exit 0, half-block glyphs rendered, ECHO+ICANON restored. Can fail: seen failing on the pre-fix code (stty via Command::output(), null child stdin -> EXIT=1, GLYPHS=0) and on an intermediate fix where spawn() leaked stdout (saved="" -> restore fails, ECHO=0). Evidence: .git/openloop-evidence/tui-pty.txt)
- **t1-screen** (T1/MVP frontend): `sh scripts/checks/t1-screen.sh && cargo test -p chip8-cli --test tui_pty && cargo test -p chip8-cli --test tui_screen_takeover` (2026-12-11, increment 6b13cda; tmux 100x40 pane seeded with shell text, real screen captured via capture-pane and compared row by row with a headless --frames 60 --screenshot reference — never the TUI's own bytes — then Esc must restore a clean working prompt. PASSes after the screen-takeover fix: alternate screen + full clear on start, CR-returned rows, \\x1b[?1049l on exit; 7 cell diffs (ball motion, capture ~f187 vs ref f60) within the documented 16-cell tolerance, 0 shell leftovers, Esc clean. Can fail: seen exit 1 on the pre-fix tree (388 cells + 26 leftover rows), on an all-black reference ("near-blank (0 lit cells)"), and on a 2-col-shifted reference (203 cells > tolerance — row-offset simulation). tui_screen_takeover.rs asserts the xterm-documented sequences (1049h/2J/1049l, no bare '\\n') and was RED on the pre-fix code (ENTER_ALT=0 CLEAR=0 LEAVE_ALT=0 BARE_NL=1))

- **verify-gate** (M1): `./verify.sh` (2026-12-11; exits 0, prints "== PASS: format, build, tests, clippy, evidence ratchet" — fmt, workspace build incl. tests, clippy -D warnings, and the evidence ratchet all pass)
- **m1-help** (M1): `./target/debug/chip8-cli --help | grep -Fxq 'usage: chip8-cli [--frames N] [--screenshot out.ppm] [--input keys.txt] ROM'` (2026-12-11; exact documented usage line, exit 0 = pass; can fail: seen exit 1 against a stub printing a wrong usage line — /tmp/opencode/wrong-cli)
- **evidence-ratchet** (M4): `sh scripts/evidence.sh` (2026-12-11; "evidence: ok (6157 bytes, 1573 non-zero)", exit 0 — runs the CLI headless on 1-chip8-logo, rejects a wrong-size frame or one below the raise-only floor `evidence.min` = 1500, raised from 1 against the logo frame's measured 1573 non-zero bytes. Can fail: floor raised above the measured count -> "frame has N non-zero bytes < evidence.min M" exit 1 (tests/test_evidence_ratchet.py test 2, seen failing on the pre-change tree where the floor was 1))
- **m4-evidence-gate** (M4): `sh scripts/checks/m4.sh` (2026-12-11; exit 0 — verify.sh prints the evidence-ratchet PASS line and the raise-only spot check works: evidence.min +1000000 makes evidence.sh fail and is restored; the floor is now meaningful — 1500 >= 1000 per tests/test_evidence_ratchet.py)
- **m7-keypress** (harness/M7 headless leg, GOAL.md #3; SHARPENED 2026-12-11 — DIRECTION M7 focus: prove play ACTUALLY STARTS, not just that input changes the frame): `sh scripts/checks/m7.sh` (exit 0; the title band rows 0x0B-0x14 matches the chip8Archive reference title.gif masks — <=8 px ratchet, measured 5 mismatched px — then after a scripted start (key 5 press+release) + HELD movement key 9 the craft sprite (0xC0/0x60/0xC0) appears, the title band is cleared (302 -> 19 px), the craft MOVES (x 2 -> 8 between the f200 and f900 samples), and bullets fire (play-area px 10 > craft 6 at f1200). danm8ku reacts to keys 5/7/8/9 press+release (ExA1 start chain, Ex9E gameplay); key 1 is inert; the game loop is slow (~9 instr/frame, sync spin) so the craft moves ~1 px / 100 frames and bullets appear only after ~f700 — sample frames are chosen accordingly. Can fail: start-only script (craft cannot move) -> "craft did not move under the held key at (2, 7) — play is not interactive" exit 1; inert key-1 script -> "no craft sprite after the scripted start — play did not start" exit 1 (both via the M7_KEYS_FILE override; pinned by tests/test_m7_play.py + tests/test_m7_input.py, RED on the pre-sharpening m7 which graded both PASS). Evidence: .git/openloop-evidence/m7-title.ppm + m7-craft200.ppm + m7-craft900.ppm + m7-fire1200.ppm)
- **danm8ku-title** (re-verify/M7 core): `cargo test -p chip8-core --test danm8ku_title` (2026-12-11; runs danm8ku 60 headless frames with game_defaults and compares the title band rows 0x0B-0x14 against masks extracted from the chip8Archive reference title.gif frame 0 — mismatch ratchet <=8 px, plus >=30 px floor. Can fail: seen failing on the pre-fix code ("frame 60 too sparse: 0 px", band mismatch 307). The PLAN probe `--frames 60` now yields 919 non-zero PPM bytes > 100.)
- **paddle-docs** (doc fix): `python3 -m unittest tests.test_paddle_docs` (2026-12-11; roms/LICENSES.md and ACCEPTANCE.md document the br8kout paddle as the hex keys "7 and 9" and not "A and D" — per the 2026-12-11 ux probe only keys 7/9 move the paddle, a/d byte-identical to no-input. Can fail: seen failing on the pre-fix docs — LICENSES "'7 and 9' not found" (2 failures), then ACCEPTANCE line 6 "A and D" + M6 "paddle moves with A/D" (2 more failures) — exact wrong values, not missing files.)
- **tui-key-map** (MVP frontend fix): `cargo test -p chip8-cli --test tui_key_map` (2026-12-11; typed '7' maps to CHIP-8 key 0x7 and typed '9' maps to CHIP-8 key 0x9 — the documented paddle keys per roms/LICENSES.md — and the pre-existing 'r' alias is kept; asserts exact Option values via chip8_cli::tui::key_from_byte. Can fail: seen RED on the pre-change mapping ("assertion `left == right` failed ... left: None, right: Some(7)"); the '9' test seen RED on the pre-'9'-mapping code ("left: None, right: Some(9)") — real wrong values, not compile errors.)
- **tui-paddle-e2e** (MVP frontend fix): `python3 tests/test_tui_paddle_keys.py` (2026-12-11; end-to-end proof that typing '7'/'9' in the TUI visibly and durably moves the br8kout paddle: python3 pty harness (TERM=xterm, 80x24, absolute-deadline drains) drives `chip8-cli --tui roms/br8kout.ch8`, decodes half-block redraws to a 64x32 grid, asserts (a) two consecutive no-key captures give the IDENTICAL lit row-30 span (stability control), (b) after 20 '7' taps the row-30 span DIFFERS from baseline (measured x30-35 -> x6-11), (c) the shifted span PERSISTS 1.2s after the burst ends (no snap-back), (d) a fresh second pty session reproduces the shift on a single tap (x30-35 -> x22-27), (e) session 3: six '7' repeats from a fresh baseline drive the paddle >=22 px into a WALL region, direction-agnostic (measured x30-35 -> x2-7 left wall) — repeats keep the key down (release rescheduled on each repeat) so the paddle is driven continuously; headless ground truth (corrected 2026-12-11): a held key drives the paddle at 4px/5 frames and WRAPS at the wall — hold 7 moves LEFT (f60 x22-28 -> f70 x14-20 -> wrap x62-63 at f90), hold 9 moves RIGHT (the old "x58-63/x2-7" wall spans were post-wrap samples), (f) session 4: six '9' repeats likewise drive the paddle into a wall region (measured x30-35 -> x58-63 right wall). (e)/(f) re-recorded 2026-12-11 after the held-key scheduling fix: the old (e)/(f) encoded the buggy toggling's end-state (a post-reset baseline / '7'-shifted position) and are phase-dependent; the wall-region form asserts the fix's continuous drive and stays valid when the later direction item lands. Can fail: seen RED in a /tmp clone with the `b'7' => Some(0x7)` arm removed — "row 30 span unchanged after a '7' burst ((30, 31, 32, 33, 34, 35))" exit 1, exactly the inert-key signature; (e)/(f) seen RED on the pre-fix scheduling (clone at the extraction commit) — "6x '7' repeats did not drive row 30 >= 22 px from baseline (30, 31, 32, 33, 34, 35) to a wall region (span (30, 31, 32, 33, 34, 35))" exit 1 — the old toggling never drives the paddle to a wall; never asserts "moves and comes back".)
- **tui-hold-key** (MVP frontend fix): `cargo test -p chip8-cli --test tui_hold_key` (2026-12-11; deterministic proof that held-key release scheduling is deterministic: chip8_cli::tui::PendingReleases — press a key, re-press 4 frames later, the key must STILL be down at frame 8 (the first press's old due frame) and released only at frame 12 (last press + KEY_TAP_FRAMES); a re-press must not disturb another key's pending release; a single tap still releases at exactly +8 frames. Expected behaviour from the 2026-12-11 [ux] M6 diagnosis + the headless ground truth that a held key stays down. Can fail: seen RED on the extraction commit (press without the cancel) — "key 7 released at frame 8 despite the re-press at frame 4 (held keys toggle off every 8 frames); due at 8: [7]" and "key 7 released at frame 8 despite the re-press at frame 4; due: [7]", 2 failed — real wrong values, not compile errors.)
- **tui-hold-key-e2e** (MVP frontend fix): `python3 tests/test_tui_hold_key.py` (2026-12-11; end-to-end proof that a HELD '7' in the TUI moves the br8kout paddle smoothly in the SAME direction as the headless key-7 hold, with no stalls: python3 pty harness (TERM=xterm, 80x24, absolute-deadline drains) drives `chip8-cli --tui roms/br8kout.ch8` at ~30Hz '7' repeats for 2s, samples row 30 every 250ms, and asserts (a) two consecutive no-key captures give the IDENTICAL span (stability control), (b) the headless `--input` reference (press 7 held at f40, sampled at deterministic f60 vs f70) moves >=4px — the direction is MEASURED IN-TEST, never hardcoded, (c) from the first window that moves >=4px in that direction, >=3 successive visible 250ms windows ALL move >=4px the SAME way (no stall, no reversal; blank round-transition windows skipped) with >=8px total — measured 4 consecutive windows, 48px, identical across 3 runs. Ground truth corrected 2026-12-11: hold-7 moves LEFT 4px/5 frames (f60 x22-28 -> f70 x14-20) and WRAPS at the wall (f90 x62-63) — the old "headless hold-7 -> x58-63 RIGHT" note was a post-wrap sample; the TUI already agrees (7=LEFT, 9=RIGHT). Can fail: seen RED (2/2 runs) in a /tmp clone with the release-scheduling fix reverted (press without the retain-cancel) — "held '7' movement stalls or reverses: only 1 consecutive same-direction windows ([(22, 23, 24, 25, 26, 27)]), expected >=4 — the key toggles off mid-hold" exit 1 — the old toggling stalls every ~8 frames.)
- **m5-paddle** (M5): `sh scripts/checks/m5.sh` (2026-12-11; keys.txt scripts hex paddle keys 7/9 press+release inside the 60-frame run (`10 7 press`/`30 7 release`/`40 9 press`/`55 9 release`); title frame non-blank, then 60-frame no-input vs `--input keys.txt` runs must differ in the bottom 6 rows only — measured 36 bytes changed, paddle row 30 moves x30-35 -> x38-43. Can fail: inert key-'a' script -> "bottom-6-rows identical ... input may not reach the core" exit 1 (seen, keys.txt restored); the embedded PPM parser once crashed on the 3-field header (`int(b'64 32')`) — fixed, tests/test_m5_keys.py red on both bugs before the fix.)

- **m6-alive** (M6): `sh scripts/checks/m6.sh` (2026-12-11 run 10; exit 0 —
  delegates to m5.sh (paddle region differs under scripted input), then runs
  br8kout headless and requires frames 30/60/90 all to differ byte-wise:
  "frames at 30, 60 and 90 all differ — Br8kout is alive headless / m6:
  PASS". Can fail: keys.txt missing or inert -> exits at the m5 leg
  ("bottom-6-rows identical ... input may not reach the core", exit 1); a
  frozen framebuffer -> the all-differ leg fails.
  Weak: proves the paddle region and frame liveness only — brick vanishing
  and score change (GOAL #1 "score changes") were covered by no automated
  check; the 2026-12-11 [ux] report saw bricks vanish but ruled score
  "CANNOT TELL" (rows 0-1 never lit). RESOLVED 2026-12-11: the ROM draws no
  score at all — see br8kout-score-ruling below.)

- **br8kout-score-ruling** (M6/GOAL #1): `python3 -m unittest tests.test_br8kout_score_ruling` (2026-12-11; pins the no-score ruling: (1) roms/br8kout.ch8 is byte-identical to the chip8Archive reference ROM (sha256 a1589caa... + 199 B, cmp-verified before recording), (2) the score region (rows 0-1) never shows digit-like lighting — sampled every 30 frames to f1200, measured max 4 lit px (the ball's trail; move-ball draws the ball at old+new position), digits would need >=8. Can fail: seen RED on a doctored ROM (one byte flipped) -> "'c8d58d4a...' != 'a1589caa...'" and on roms/1-chip8-logo.ch8 (full-screen) -> "15 not less than 8 : rows 0-1 lit=15 at frame 30" — real wrong values, not vacuous. BR8KOUT_ROM env overrides the ROM for those controls.)

- **m2-logo** (M2): `sh scripts/checks/m2.sh` (2026-12-11; renders
  `roms/1-chip8-logo.ch8` + `roms/2-ibm-logo.ch8` 30 headless frames, both
  pixel-exact — 0 mismatch px, ratchet M2_MAXDIFF=0 — against the upstream
  suite's own reference PNGs stored in `scripts/checks/refs/` (amber-toned
  768x384; compare = luminance-binarised, NEAREST 12x downscale, per the
  suite README's documented logo screens). Can fail: seen exit 1 "mismatch
  2048 px" with the pre-fix RGB-exact/bicubic comparison, and exit 1 when the
  reference is deliberately swapped for a solid-white PNG
  (tests/test_m2_refs.py, both directions), and exit 1 "mismatch 1 px" when
  the real reference is perturbed by a single 12x12 block
  (tests/test_m2_strength.py — proves the ratchet catches single-pixel-scale
  defects proportionally, audited 2026-12-11: ref luminance 106/196 straddle
  the 127 threshold, refs byte-identical to upstream, inverted frame -> 2048).
  Evidence:
  .git/openloop-evidence/m2-chip-8-logo.ppm + m2-ibm-logo.ppm)

- **m3-opcode-tests** (M3): `sh scripts/checks/m3.sh` (2026-12-11; four legs,
  exit 0 = pass: (1) `roms/3-corax+.ch8` + `roms/4-flags.ch8` at 300 headless
  frames pixel-match the upstream suite's own reference PNGs in
  `scripts/checks/refs/{corax+,flags}.png` (luminance-binarised, NEAREST 12x
  downscale, as m2) — flags 0 mismatch px (ratchet 0), corax+ 2 px against a
  measured ceiling of 2 (stable at (47,23)/(49,24) across all 64 quirk
  combinations and 60..5000 frames, so the pass screen has no failure marks;
  not a golden of our own output); (2) 6-keypad: scripted `10 1 press` /
  `50 1 release` selects the Ex9E test and `100 4 press` must toggle exactly
  the 42 px of key 4's documented cursor block (16,9)-(22,14, from the ROM's
  own `16 9 # 4` + 6-row 0b11111110 cursor data) and light strictly more
  pixels there than before the press; (3) 7-beep: the headless run must report
  `beep: sound timer set in N of M frames` with N > 0 (chip8-cli reports
  Cpu::beep(); a silent ROM reports nothing, so the leg is discriminative);
  (4) quirks defaults documented in chip8-core/src/quirks.rs. Can fail: seen
  exit 1 "3-corax+ mismatch 2 px" with M3_MAXDIFF=0, exit 1 "mismatch" with a
  solid-white flags.png swapped in, exit 1 "changed pixels outside the
  documented cursor block: (24,23).." with an inert key-0 script, and exit 1
  "mismatch 2048 px" on the pre-fix RGB-exact comparison
  (tests/test_m3_refs.py: 3 tests, red on the pre-fix script). Evidence:
  .git/openloop-evidence/m3.txt + m3-corax+.ppm/m3-flags.ppm/m3-keypad-*.ppm)

**Failing / inconclusive ground truth (2026-12-11, run once each):**

- `sh scripts/checks/t2-keys.sh` → exits 1 on the pre-fix tree by design
  (RED-first T2 reproduction, 2026-12-11): the TUI paddle does not answer
  'a'/'d' — key_from_byte maps b'a' => 0xA / b'd' => 0xD, inert for br8kout
  (headless: held hex A/D frames byte-identical to no-input), so the tmux
  capture-pane row-y30 span is unchanged after 20-tap bursts ((30,35) ->
  (30,35) for both) against the known-good headless reference (held hex 7 =
  LEFT (30,35)->(18,23), hex 9 = RIGHT (30,35)->(42,47) at f75 — never the
  TUI's own bytes). Discriminative both ways (T2_BEFORE/T2_AFTER_A/T2_AFTER_D
  pane overrides): a simulated fixed-state pane (a LEFT 60 px, d RIGHT 60 px,
  calibrated from a real tmux '7'-burst run) exits 0; a direction-swapped pane
  exits 1 ("cyclic left shift 4 px, need 40..63"); an inert pane exits 1.
  Flips to exit 0 when the T2 key-map fix (PLAN "Urgent — T2" item 2) lands;
  move the bullet to the passing section then. Evidence:
  .git/openloop-evidence/t2-keys.txt + t2-before/after-a/after-d.txt +
  t2-ref-*.ppm/t2-ref*.txt
- `./target/debug/chip8-cli --frames 60 --screenshot f.ppm roms/danm8ku.ch8`
  → RESOLVED 2026-12-11 (was BLANK, 13 non-zero bytes): root cause was the
  load/store-increment quirk default, not a missing opcode; see the
  danm8ku-title bullet above (919 non-zero bytes at 60 frames now).
- `roms/7-beep.ch8` frame blank at 60 frames — INCONCLUSIVE, not a verdict:
  the suite README says the speaker icon flashes in SOS morse pattern, so a
  gap frame is expected sometimes; the M3 reference picture decides.
  RESOLVED 2026-12-11 for the CLI leg: run_headless now reports
  `beep: sound timer set in 30 of 60 frames (peak 10)` for 7-beep and nothing
  for a silent ROM (chip8-cli/tests/beep_report.rs); m3.sh grades it.
- All 8 non-quirks ROMs run headless exit 0 with a 6157-byte PPM; nonzero
  bytes: logo 1573, ibm 703, corax+ 1702, flags 838, keypad 985, beep 13,
  br8kout 916, danm8ku 919 (after the quirk fix; was 13). Br8kout is alive
(frames differ at 30 vs 60) and renders byte-identical frames under both
load/store-increment settings.
- Reference compares run but fail on missing fixtures (harness exists; each
  run once 2026-12-11): `sh scripts/checks/m2.sh` → RESOLVED 2026-12-11
  (refs stored under `scripts/checks/refs/`, both logos pixel-exact, see
  m2-logo bullet); `m3.sh` → RESOLVED 2026-12-11 (corax+/flags refs stored,
  see m3-opcode-tests bullet); `m5.sh` → RESOLVED 2026-12-11 (keys.txt created with M5, see m5-paddle
  bullet); `m6.sh` → RESOLVED 2026-12-11 run 10 (delegates to m5.sh, then
  frames 30/60/90 all differ — "Br8kout is alive headless / m6: PASS",
  exit 0);
  `m8.sh` exits 1 — version lines missing (`grep -c '^version'` = 0 root /
  1 core / 1 cli, the check needs 3). Passing today (run 11, each run once —
  same result as run 10): `m1.sh`, `m2.sh`, `m3.sh`, `m4.sh`, `m5.sh`,
  `m6.sh`, `m7.sh`, evidence.sh, `./verify.sh`; tui_pty and danm8ku_title run
  inside `./verify.sh`.
- Run 22 (2026-12-11, every ground-truth check run exactly once):
  `sh scripts/evidence.sh` -> "ok (6157 bytes, 1573 non-zero)" exit 0;
  `./verify.sh` -> full "PASS: format, build, tests, clippy, evidence
  ratchet" exit 0; `m1.sh`, `m2.sh` (both logos 0 mismatch px vs
  scripts/checks/refs), `m3.sh` (flags 0 px; keypad cursor-block, beep and
  quirks legs pass), `m4.sh`, `m5.sh` (36 bytes changed in bottom 6 rows),
  `m6.sh` (frames 30/60/90 all differ), `m7.sh` ("input changes the frame at
  matched frame counts (600)") all exit 0. `sh scripts/checks/m8.sh` exits 1
  solely on the version leg — "m8: version lines missing (PLAN M8 check)"
  (root Cargo.toml has no version line: 0/1/1, and the leg's
  `grep -c '^version' ... | grep -q 3` is unsatisfiable as written —
  per-file `file:count` output never contains "3"). Owned by the open M8
  item (PLAN names the root version line AND the m8.sh version-leg fix);
  no new increment added.

Weak-check note: the skeleton/evidence checks prove "not blank + exact size",
which proves little about correctness — pixel-match ratchets against the
upstream references named in REFERENCES.md replace them (M2/M3; never a
golden recorded from our own output while the screen is wrong). RESOLVED 2026-12-11 (M4): `evidence.min` raised 1 -> 1500 against the logo
frame's measured 1573 non-zero bytes (tests/test_evidence_ratchet.py).
Still weak
right now (2026-12-11, run 11):
`m7.sh` proves input changes the frame, not that play starts (craft moves /
fires) — the M7 item says so explicitly. Also weak: the [ux] items are covered
only by marker-grep checks on NOTES.md (`grep '^- \[ux\] ... report'`) — the
marker proves a report exists, not that its content is real; QA reviewing the
pasted observed output is the true strengthener. (Run 11 rewrote the old
`test -s reports/*.md` checks: the [ux] role may only write NOTES.md/PLAN.md,
so those files were unreachable.)

Run 22 (2026-12-11): same two weaknesses stand. `m7.sh` still grades only
input-changes-frame — the strengthening is owned by the M7 milestone item
("M7 closes only when the check shows play actually starting, sharpening
m7.sh if needed"), not a separate increment. The `--help` --tui line naming
the paddle keys is covered by NO passing check yet (paddle-docs grades
roms/LICENSES.md and ACCEPTANCE.md only; m1.sh grades the usage line only) —
the consolidated docs fix item (below M7 in PLAN.md) adds that assertion.

Run 23 (2026-12-11, every check run exactly once): evidence.sh, ./verify.sh,
m1–m7 all PASS exit 0. The run-22 m7 weakness is RESOLVED: m7.sh was
sharpened (increment c743078, QA-PASS) and now grades play actually starting
— title band vs the reference title.gif (5 mismatched px <= 8 ratchet),
craft sprite appears and MOVES under held key (x 2 -> 8), title band cleared
(302 -> 19 px), bullets fire. `sh scripts/checks/m8.sh` still exits 1 solely
on the version leg ("version lines missing (PLAN M8 check)") — owned by the
open M8 item, no new increment. The `--help` --tui paddle-keys assertion is
still covered by NO passing check; the consolidated docs fix item now sits
below M8 in PLAN.md (failing check first, polish after). Harness gotcha
re-confirmed: piping a check script into head/tail masks its exit code
(`| tail` reports tail's status) — read exit codes via redirection.

Run 24 (2026-12-11, every check run exactly once, exit codes read via
redirection): evidence.sh ("ok (6157 bytes, 1573 non-zero)"), ./verify.sh
("== PASS: format, build, tests, clippy, evidence ratchet"), m1.sh, m2.sh
(both logos 0 mismatch px), m3.sh (corax+ 2 px <= 2, flags 0 px, keypad
cursor block, beep, quirks legs), m4.sh, m5.sh (36 bytes bottom 6 rows),
m6.sh (frames 30/60/90 all differ), m7.sh (title band 5 px, craft moves
x2->8, bullets fire) — all exit 0, same outputs as run 23. `sh
scripts/checks/m8.sh` still exits 1 solely on the version leg ("version
lines missing (PLAN M8 check)") and all three `grep -q '^version =
"0.1.0"'` legs fail (root Cargo.toml has no version line). Owned by the
open M8 item (PLAN names the root version line AND the m8.sh version-leg
fix); no new increment.

Run 25 (2026-12-11, every check run exactly once, exit codes read via
redirection): evidence.sh ("ok (6157 bytes, 1573 non-zero)"), ./verify.sh
("== PASS: format, build, tests, clippy, evidence ratchet"), m1.sh, m2.sh
(both logos 0 mismatch px vs scripts/checks/refs), m3.sh (corax+ 2 px <= 2,
flags 0 px, keypad cursor block, beep, quirks legs), m4.sh, m5.sh (36 bytes
bottom 6 rows), m6.sh (frames 30/60/90 all differ), m7.sh (title band 5 px,
craft moves x2->8, bullets fire) — all exit 0, identical to runs 23–24.
`sh scripts/checks/m8.sh` still exits 1 solely on the version leg ("version
lines missing (PLAN M8 check)"); tree verified this run: root Cargo.toml has
no version line while chip8-core/ and chip8-cli/ carry `version = "0.1.0"`.
Owned by the open M8 item; no new increment. Run 24's dead mid-attempt M8
leftovers (root Cargo.toml, m8.sh edits, tests/test_m8_version.py) were
discarded by the harness — `git status` empty before these checks, so the M8
increment must land fresh.

Run 26 (2026-12-11, every ground-truth check run exactly once, exit codes read
via redirection): evidence.sh ("ok (6157 bytes, 1573 non-zero)"), ./verify.sh
("== PASS: format, build, tests, clippy, evidence ratchet"), m1.sh, m2.sh (both
logos 0 mismatch px vs scripts/checks/refs), m3.sh (corax+ 2 px <= 2, flags 0 px,
keypad cursor block, beep, quirks legs), m4.sh, m5.sh (36 bytes bottom 6 rows),
m6.sh (frames 30/60/90 all differ), m7.sh (title band 5 px, craft moves x2->8,
bullets fire) — all exit 0, identical to runs 23–25. `sh scripts/checks/m8.sh`
still exits 1 solely on the version leg ("version lines missing (PLAN M8 check)");
root Cargo.toml still has no version line — owned by the open M8 item, no new
increment. NEW — T1 (urgent user bug): the TUI is NOT playable over SSH — it
never clears the screen (bricks over shell text, rows misplaced, leftover shell
after exit; tmux 3.4 is installed, and one grep of chip8-cli/src/tui.rs shows no
clear/alternate-screen handling). WEAK-CHECK ruling: `tui-pty` reads raw bytes
only and cannot observe the real screen state, so it proved little about the
frontend the user reported broken; the T1 re-verify item adds
scripts/checks/t1-screen.sh (tmux capture-pane compared row by row against a
headless `--screenshot` reference, never our own output) as the frontend
strengthener — it does not exist yet and MUST exit 1 (RED) on today's tree by
design.

Run 27 (2026-12-11, lead; every ground-truth check run exactly once, exit
codes read via redirection, never pipes): ALL GREEN — evidence.sh ("ok
(6157 bytes, 1573 non-zero)"), ./verify.sh (full "PASS: format, build,
tests, clippy, evidence ratchet"), m1.sh, m2.sh (both logos 0 mismatch px
vs scripts/checks/refs), m3.sh (corax+ 2 px <= 2, flags 0 px, keypad cursor
block, beep, quirks), m4.sh (raise-only spot check), m5.sh (36 bytes bottom
6 rows), m6.sh (frames 30/60/90 all differ), m7.sh (title band 5 px, craft
moves x2->8, bullets fire), m8.sh (version leg passes — root Cargo.toml
version line landed, increment b42a5fe) and the three `grep -q '^version =
"0.1.0"'` legs all exit 0. T1 CLOSED: `sh scripts/checks/t1-screen.sh &&
cargo test -p chip8-cli --test tui_pty` -> exit 0 ("7 cell diffs within the
16-cell tolerance, 301 lit cells, no shell text remains outside it; Esc
restored a clean, working shell prompt"; tui_pty 1 passed) — TICKETS.md T1
marked `- [x]`. No failing or contradicting checks this run; the only
unchecked PLAN items are post-MVP polish (the consolidated --help/tui.rs
docs fix first, then [devops]/[ux] items, final regression last). Weak-check
notes above stand unchanged (marker-grep [ux] checks are strengthened by QA
reviewing pasted output).

Run 29 (2026-12-11, lead; every ground-truth check run exactly once, exit
codes read via redirection): evidence.sh ("ok (6157 bytes, 1573 non-zero)"),
./verify.sh (full "PASS: format, build, tests, clippy, evidence ratchet"),
m1.sh, m2.sh (both logos 0 mismatch px vs scripts/checks/refs), m3.sh (corax+
2 px <= 2, flags 0 px, keypad cursor block, beep, quirks legs), m4.sh, m5.sh
(36 bytes bottom 6 rows), m6.sh (frames 30/60/90 all differ), m7.sh (title
band 5 px, craft moves x2->8, bullets fire), m8.sh (version leg passes) and
the three `grep -q '^version = "0.1.0"'` legs — ALL exit 0, identical to runs
23–28. No failing or contradicting checks. NEW — T2 (urgent user bug): the
TUI key map is NOT the COSMAC VIP layout (measured chip8-cli/src/tui.rs:
b'a' => Some(0xA), b'd' => Some(0xD), digit-key arms '1'-'9' and an 'r'
alias). Filed as three increments in PLAN.md "Urgent — T2": reproduce
(scripts/checks/t2-keys.sh — tmux send-keys 'a'/'d' bursts vs the headless
hex-7/9 reference, never the TUI's own bytes — does not exist yet and MUST
exit 1 on today's tree by design), fix (exact VIP map + red-first test
rewrites), docs (keyboard keys A/D, WASD everywhere; README.md to be
created). GOAL-CHANGE ruling (run 29): the paddle-docs and tui-key-map
bullets above pin the OLD hex/digit mapping and the M7 "digit '5'" wording —
they are superseded by T2 and rewritten by its increments (the run-18 "do not
reopen" clause is dropped; the direction/hold-key facts and the headless hex
ground truth stand). The former consolidated docs `fix:` item was deleted
from PLAN.md as superseded; its assertion-shape lessons carry into T2's docs
increment.
