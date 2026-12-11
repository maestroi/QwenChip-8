# CHECKS.md — ground-truth checks (one bullet per check that passes right now)

Checks that pass right now (2026-12-11; skeleton increment, the [checks]
acceptance-harness increment, and a lead run of every milestone target m2–m7):

- **verify** (M1): `./verify.sh` — exits 0 printing `PASS: fmt, build, tests, clippy`.
  Seen failing for real: `no Cargo.toml` on the fresh bootstrap, and a clippy
  `-D warnings` failure (unnecessary_lazy_evaluations) during the skeleton work.
- **rom-list-pty** (M2): `./check.sh m2` — python3-pty drives the real binary:
  the list shows every `roms/*.ch8` with title + how-to line (compared against
  the roms/ directory contents, nothing hardcoded), arrows move the selection,
  Enter shows half-block game pixels, Esc returns to the list, q quits leaving
  the cursor visible, echo on, prompt on a clean line. Exit 0 = all of it
  (real output: `m2 ok: list (all ROMs, title+how-to), arrows, Enter, Esc/q,
  cursor shown, echo on, prompt back`). Seen failing on deliberately wrong
  input: the same script pointed at a stub binary with no list gives
  `FAIL: timeout waiting for b'Up/Down move, Enter plays, Esc or q quits'`,
  exit 1. Evidence: `.git/openloop-evidence/m2.txt`.
- **br8kout-play** (M3): `./check.sh m3` — python3 drives the real binary
  headless and compares pixels: paddle pixels slide left with A and right
  with D (baseline min-x vs held-key min-x, ≥6 px apart), the ball in the open
  field moves across ≥8 distinct x and ≥6 distinct y with ≥2 direction
  reversals, and the brick field (rows 0-15) loses ≥20 px between frames 200
  and 900. Exit 0 = all of it (real output: `m3 ok: paddle A/D slide
  (30->18/42), ball bounced (3 reversals), bricks 288->162`). Seen failing on
  deliberately wrong input: the same script with BIN pointed at a stub binary
  writing a blank PPM gives `FAIL: m3: no paddle pixels found`, exit 1.
  Evidence: `.git/openloop-evidence/m3.txt`.
- **acceptance-alignment** (M3): `cargo test -p chip8-cli --test acceptance_alignment`
  — pins that GOAL.md success #1, ACCEPTANCE.md M3 and the check.sh m3 target
  state one observable behaviour (paddle A/D slide, ball bounce, bricks clear,
  brisk motion, 7 inst/frame) and that GOAL.md demands no score. Exit 0 = pass.
  Seen failing on deliberately wrong input: against the pre-2026-12-11-ruling
  GOAL.md it fails with `GOAL success #1 must not demand the unsourcable
  'score changes'`, exit 1 (real red run before the GOAL.md edit).
- **danm8ku-play** (M4): `./check.sh m4` — headless danm8ku pixel facts: the
  title matches the danm8ku.8o bitmap, a key press starts the game, the ship
  moves with W A S D (hex 5 7 8 9), bullet waves appear. Exit 0 = all of it
  (real output 2026-12-11, after the T1 core fix: `m4 ok: title vs danm8ku.8o
  bitmap mismatches=0, key starts game (74px), WASD moves ship, bullets 0->26
  mid-field px over f30..f600`). The former weak title assertion (self-counted
  "345px" — the border alone reached it, hiding T1's missing logo) is now the
  bitmap comparison below; the bullet-growth threshold was likewise re-grounded:
  the pre-fix game mis-cleared its bullet table (the .8o clear loop writes
  32×8 bytes only when I advances), leaving 31 phantom bullets, so the old
  "growth" numbers described a corrupted state — the new assertion samples the
  mid field over f30..f600 (>= 12 px = >= 2-3 bullets per the .8o 4-6 px bullet
  sprites, and range >= 16 = waves move).
- **danm8ku-title-bitmap** (T1, 2026-12-11): `python3 checks/pixels.py m4-title`
  — danm8ku's title rows (f30, no keys) vs the known-good DANM8KU bitmap:
  parses the 10x8-byte `: title` block from danm8ku.8o (REFERENCES.md URL;
  never vendored) and maps it the way the ROM's own title_screen loop draws it
  (disassembly-verified: roms/danm8ku.ch8 0x2CA..0x2E2 — byte k to row
  11 + k//8, x = 56 - 8*(k%8), MSB leftmost). Exit 0 = 0 mismatching pixels of
  the 307 lit ones. Seen failing on the pre-fix binary (FX55/FX65 left I
  unchanged, logo never drawn): `FAIL: m4: title rows 11-20 differ from the
  danm8ku.8o bitmap: 307 mismatching pixels (e.g. [(2, 11), (3, 11), (4, 11),
  (5, 11)])`, rc=1.
- **ibm-reference** (M5, partial): headless 2-ibm-logo compared against the
  reference picture fetched by the loop (`.git/openloop-ref/ibm-logo.png`,
  never vendored). Box-downscale the 12x reference to 64x32 and count mismatching
  pixels; exit 0 only at zero mismatches. Real output: `ibm mismatches: 0`, exit 0.
  Seen failing on deliberately wrong input: same comparison against
  1-chip8-logo's screen gives `mismatches: 546`, exit 1.
  Command:
  `./target/debug/chip8-cli --headless --frames 10 --screenshot /tmp/opencode/ibm.ppm roms/2-ibm-logo.ch8 && python3 -c "from PIL import Image; ours=Image.open('/tmp/opencode/ibm.ppm').convert('L'); ref=Image.open('.git/openloop-ref/ibm-logo.png').convert('L').resize((64,32),Image.BOX); m=sum(1 for x,y in zip(ref.getdata(),ours.getdata()) if (x>127)!=(y>127)); print('ibm mismatches:',m); raise SystemExit(1 if m else 0)"`
- **flags-reference** (M5): `python3 checks/pixels.py check-screen roms/4-flags.ch8 2000 flags.png`
  — renders the flags ROM headless and compares it against flags.png fetched at
  runtime from the REFERENCES.md URL (box-downscale the 12x picture to 64x32,
  threshold, count). Exit 0 = 0 mismatches (real output: `mismatches=0`).
  Seen failing on deliberately wrong input: the same command against
  roms/3-corax+.ch8 gives `mismatches=702`, exit 1.
  Evidence: `.git/openloop-evidence/flags-reference.txt`.
- **corax-reference** (M5): `python3 checks/pixels.py check-screen roms/3-corax+.ch8 2000 corax+.png`
  — exit 0 = 0 mismatches (real output: `mismatches=0`). Seen failing on
  deliberately wrong input: the same command against roms/4-flags.ch8 gives
  `mismatches=702`, exit 1. Evidence: `.git/openloop-evidence/corax-reference.txt`.
- **keypad-grid** (M5): `python3 checks/pixels.py keypad-grid` — selects the
  Ex9E test through the 6-keypad menu (press 1, then release: the menu's
  waitKeyRelease blocks while a key is held), presses all 16 keys, and requires
  each to toggle its 7x6 cursor box at the position the ROM's own
  keypad-coordinates table gives, with no pixels changed outside the boxes.
  Exit 0 = all 16 boxes light (real output: 672 px, none outside). Seen
  failing on deliberately wrong input: a keys script missing the `v` press
  leaves that box at 0 px changed, FAIL. Evidence:
  `.git/openloop-evidence/keypad-grid.txt`.
- **narrow-list** (fix: list at narrow widths): `python3 checks/narrow_list.py`
  — runs the real binary in tmux at 100x40 and inspects the rendered screen:
  the footer hint is whole at column 0 (begins with its first key name "U"),
  no stray fragment rows from wrapped lines, every description intact or
  cleanly elided (ends "." or "…"), one row per roms/*.ch8. Exit 0 = all of it
  (real output: `narrow-list ok: 100x40 footer whole at col 0, no stray
  fragment rows, every description intact or cleanly elided`). Seen failing on
  the pre-fix binary (deliberately wrong input):
  `FAIL: footer hint is not whole / does not begin with its first key name:
  [a Up/Down move, Enter plays, Esc or q quits]`, exit 1 — the wrapped
  Danm8ku fragment garbled the footer. Evidence:
  `.git/openloop-evidence/narrow-list.txt`. Driven by
  `cargo test -p chip8-cli --test narrow_list` (was red on the old draw_list,
  green after).
- **tap-release** (fix: TUI holds keys forever): `python3 checks/tui_tap.py` —
  drives the real binary on a pty: a single 'd' tap in br8kout moves the 6px
  paddle off its start and holds it still (a position is only reported after
  5 consecutive identical reads — the ball momentarily beside the paddle
  makes a 7-block row that a single sample misreads; a paddle that keeps
  sliding never stabilises), and a '1' tap at 6-keypad leaves the view
  animating (more than one distinct frame within 1.2 s — a frozen view means
  the held key swallowed the tap). Exit 0 = both (real output: `tap ok:
  br8kout 'd' tap nudges then stops within ~0.5 s; 6-keypad keeps animating
  after a tap`). Seen failing on the pre-fix binary (deliberately wrong
  input, re-run 2026-12-11 after the stability-filter rework via
  `CHIP8_TUI_BIN=/tmp/opencode/prefix-wt/target/debug/chip8-cli`, a build of
  5186d42 — the commit before the keys fix): `FAIL: br8kout tap: the paddle
  kept sliding with no further input: (30, 35) -> (14, 19) -> (42, 47) (keys
  held forever)`, exit 1 — the reworked filter did not neuter the check.
  Original pre-fix failure: `(30, 35) -> (50, 55) -> (18, 23)` and
  `FAIL: 6-keypad tap: the 6-keypad view froze after a tap — the held key
  swallowed it (no release synthesised)`. Evidence:
  `.git/openloop-evidence/tap.txt` (tmux 100x40: paddle 30 -> 38 on one tap,
  static at t+0.5/0.8/1.5 s; 6-keypad menu -> grid on a '1' tap). Driven by
  `cargo test -p chip8-cli --test tui_tap` (was red on the old play_game,
  green after).
- **tap-detection-self-test** (fix: TUI holds keys forever):
  `cargo test -p chip8-cli --test tap_detection` (runs `python3
  checks/tui_tap.py --self-test`) — the paddle-detection logic on synthetic
  frames with observed real values: the clean 6px run reads as (30, 35), the
  ball-adjacent 7-block row misreads as its first 6 columns (33, 38) and the
  stability filter drops it, a sliding paddle never reports a stable run.
  Exit 0 = all pass (real output: `tap self-test ok: 6px paddle run detected,
  ball-adjacent misread filtered, sliding paddle never stabilises`). Seen
  failing twice: the Rust test was red before the self-test mode existed,
  and the first self-test draft failed its own case (`transient
  ball-adjacent misread is filtered out: got None, want (30, 35)` — one feed
  short of the streak).
- **ball-loss-banner** (fix: Losing the ball gives no feedback):
  `python3 checks/ball_loss.py` — python3-pty drives the real binary: at
  br8kout's deterministic ball drop (the screen clears to 0 lit px at ROM
  frame 340, measured headless; ~6 s of play) a visible `BALL LOST` banner
  must appear, and afterwards the bricks must redraw (the game restarts) and
  the view must keep drawing. Exit 0 = all of it (real output: `ball-loss ok:
  BALL LOST shown at the ball drop (screen clear), bricks redraw — game
  restarts, view keeps drawing`; 2 stable runs). Seen failing on the pre-fix
  binary (built at db454ca, `CHIP8_TUI_BIN=` pointing at it): `FAIL: no
  'BALL LOST' banner within 30 s of play — the ball drop clears the screen
  with no feedback (the ROM restarts silently)`, exit 1. The detection rule
  itself is pinned by `cargo test -p chip8-cli --test ball_loss` against
  values measured on the real ROM (losses at frames 340/864/1386; brick
  erosion 288->162, serve hint, intro rise and ball-in-flight are not
  losses). Evidence: `.git/openloop-evidence/ball-loss.txt` (incl. the tmux
  100x40 play: banner at row 20 ~6 s in, 8 brick rows redrawn after).
- **headless-contract** (M6): `./check.sh m6` — a valid headless run exits 0
  and writes a real Netpbm P6 PPM: `P6\n64 32\n255\n` header + RGB triplets
  (6157 bytes), which ImageMagick `identify` must open as a 64x32 PPM (T2 fix
  2026-12-11: the old 2061-byte 1-byte/px pin was a golden of our own invalid
  output — `identify` rejected it; the pin is replaced by this real-reader
  assertion); a bogus path and an empty ROM each give one `chip8-cli:`-prefixed
  line, exit 1, never "panicked". Exit 0 = all of it (real output: `m6 ok:
  headless contract holds (valid run, bogus path, empty ROM)`). Seen failing
  on deliberately wrong input: an old-format file (P6 header + 2048 bytes)
  gives `identify-im6.q16: unable to read image data` rc=1, so the assertion
  fails closed on the invalid stream.
- **navigation-pty** (M7): `./check.sh m7` — python3-pty drives the real binary:
  Esc in a game returns to the list, Esc in the list quits, and the terminal is
  clean after both (cursor visible, echo on, prompt on a clean line). Exit 0 =
  all of it (real output: `m7 ok: Esc game->list, Esc list->quit, terminal clean
  (cursor shown, echo on, prompt back)`).

Not passing right now: `./check.sh m8` — fails only on `no git tag v0.1.0
matching the Cargo.toml version`, by design until the [M8] tagging increment
(PLAN.md); every check before it passes.

Weak-check notes (checks to strengthen or not trust as sole proof):

- The `[skeleton]` check (`chip8-cli --headless --frames 300 --screenshot ... roms/br8kout.ch8`
  exits 0, PPM header `P6 64 32`) is weak by design — exit-0/file-exists class: it proves the
  binary runs, not that the ROM emulates. Behavioural proof lives in M3 (paddle/ball/brick
  pixels move between screenshots) and M5 (test-ROM screens vs the REFERENCES.md pictures).
  Any milestone whose only check is of this class gets a strengthening increment (compare
  against a known-good reference, assert exact values) before it is trusted.
- The **tap-release** check (`python3 checks/tui_tap.py`) is weak for the 6-keypad
  claim: it drives a SINGLE tap only (br8kout 'd' nudges and stops; the 6-keypad
  view keeps animating after one '1' tap) and never sends a SECOND or subsequent
  tap, so it passes while the open 6-keypad `fix:` item (multi-key taps dead after
  the first) stands. The fix must extend this check to multi-key taps and be seen
  red on the current binary before 6-keypad is trusted in the real frontend.
- Evidence files, when produced, must be named per check: `<check>.png/.ppm` (our frame),
  `<check>.ref.png` (reference), `<check>.txt` (text report), under the git dir's
  `openloop-evidence/` — overwrite, never numbered copies (LESSONS.md).
