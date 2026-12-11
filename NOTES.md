# Notes (older entries: NOTES-archive.md)

## 2026-12-11 [devops] session

- **Pipeline landed (commit 4b92310).** `.github/workflows/ci.yml`: push +
  pull_request on ubuntu-latest, dtolnay/rust-toolchain@stable with rustfmt +
  clippy components, actions/cache@v4 over the cargo registry index/cache,
  ~/.cargo/git and `target` keyed on `hashFiles('**/Cargo.lock')`, then
  `./verify.sh` — the one gate (fmt check, build --all-targets, tests, clippy
  `-D warnings`), which fails closed. `.github/workflows/release.yml`: pushed
  `v*` tags (refs/tags/v*) → verify the tag matches the workspace version
  (sed on the root Cargo.toml), `cargo build --release --locked` (linux
  x86_64 on ubuntu-latest), awk-extract that version's CHANGELOG.md section
  (`## v<ver>` or `## <ver>`) into release-notes.md (fails closed if empty),
  publish via softprops/action-gh-release@v2 with `fail_on_unmatched_files`.
- **Versioning:** root Cargo.toml gained `[workspace.package] version =
  "0.1.0"` — the single source of truth; chip8-core and chip8-cli now carry
  `version.workspace = true`. Cargo.lock stayed byte-identical (`git diff
  --stat Cargo.lock` printed nothing) and the gate stayed green:
  `./verify.sh` -> `== PASS: fmt, build, tests, clippy`, rc=0 (clippy shows
  `Checking chip8-core v0.1.0` / `chip8-cli v0.1.0`, so inheritance resolves).
  CHANGELOG.md carries one section per version; `## v0.1.0` is the first.
- **Workflow validation (real runs):** actionlint was NOT installed
  (`command -v actionlint` -> rc 1); downloaded actionlint 1.7.12 linux amd64
  to /tmp/opencode and ran it on both files -> no findings, rc=0. PyYAML parses
  both files (note: PyYAML is YAML 1.1, so the `on:` key reads back as `True` —
  a PyYAML quirk, not a file defect; GitHub and actionlint parse `on:` fine).
  Release logic simulated locally both ways, no tag created: tag v0.1.0 ->
  `MATCH OK` rc=0; tag v9.9.9 -> `::error::tag v9.9.9 does not match Cargo.toml
  version 0.1.0` rc=1; awk extraction yields the v0.1.0 section text and is
  empty for v9.9.9 (workflow then fails closed).
- **check.sh m8** now fails only at `no git tag v0.1.0 matching the
  Cargo.toml version` — every check before it passes (ci push/PR/verify,
  release refs/tags/v*/--release, version in Cargo.toml, CHANGELOG section).
  The tag is deliberately not created in this increment; M8 proves the pipeline
  end to end with a real tag. m8 exits before its README greps, so those were
  verified manually: `grep -Eiq install|how to play|key ?map README.md` all OK.
- **Fresh-clone proof** — README "Option 2: build from source" followed alone,
  in a temporary clone at commit 4b92310:

  ```
  $ git clone -q . /tmp/opencode/fresh-clone-SeEOMI    # = git clone . $(mktemp -d)
  $ cd /tmp/opencode/fresh-clone-SeEOMI
  $ git log --oneline -1
  4b92310 openloop: [devops] CI + release workflows, workspace versioning, CHANGELOG.md, README
  $ ls .github/workflows/
  ci.yml
  release.yml
  $ cargo build --release --locked
     Compiling rustix v1.1.6
     Compiling log v0.4.35
     Compiling scopeguard v1.2.0
     Compiling syn v2.0.119
     Compiling lock_api v0.4.14
     Compiling bitflags v2.13.2
     Compiling litrs v1.1.0
     Compiling errno v0.3.15
     Compiling mio v1.2.5
     Compiling signal-hook-registry v1.4.9
     Compiling linux-raw-sys v0.12.1
     Compiling parking_lot v0.12.5
     Compiling signal-hook-mio v0.2.5
     Compiling document-features v0.2.12
     Compiling chip8-core v0.1.0 (/tmp/opencode/fresh-clone-SeEOMI/chip8-core)
     Compiling derive_more-impl v2.1.1
     Compiling derive_more v2.1.1
     Compiling crossterm v0.29.0
     Compiling chip8-cli v0.1.0 (/tmp/opencode/fresh-clone-SeEOMI/chip8-cli)
      Finished `release` profile [optimized] target(s) in 7.94s
  build rc=0
  $ ls -la target/release/chip8-cli
  -rwxrwxr-x 2 openloop openloop 718280 Dec 11 12:30 target/release/chip8-cli
  (ELF 64-bit LSB pie executable, x86-64, dynamically linked, not stripped)
  $ ./target/release/chip8-cli --help
  chip8-cli — CHIP-8 in your terminal

  Usage:
    chip8-cli                          full-screen ROM list
    chip8-cli ROM.ch8                  play a ROM
    chip8-cli --headless --frames N --screenshot out.ppm
           [--keys keys.txt] [--speed N] ROM.ch8

  keys.txt lines: <frame> <keyboard key> <press|release>, e.g. '10 a press'.

  Keypad (COSMAC VIP map, lower and upper case):
    1 2 3 4   ->  1 2 3 C
    Q W E R   ->  4 5 6 D
    A S D F   ->  7 8 9 E
    Z X C V   ->  A 0 B F

  Speed (instructions per frame): br8kout 7, danm8ku 1000, others 15;
  --speed N overrides. Timers tick at 60 Hz.
  help rc=0
  $ ./target/release/chip8-cli --headless --frames 300 --screenshot /tmp/opencode/fresh-clone-shot.ppm roms/br8kout.ch8
  headless rc=0
  PPM header: magic=P6 dims=64x32 maxval=255, 13-byte header + 2048 data bytes
  = 2061 bytes total — exactly the size check.sh m6 enforces.
  $ ./target/release/chip8-cli --headless --frames 5 --screenshot /tmp/opencode/x.ppm roms/missing.ch8
  chip8-cli: cannot read roms/missing.ch8: No such file or directory (os error 2)
  error rc=1
  ```

  Observation for the record (not touched here — source changes are out of
  devops scope): the existing PPM writer emits one byte per pixel (0xFF lit /
  0x00 off; chip8-cli/src/lib.rs `ppm_bytes`), so the file is 2061 bytes, not
  the 6157 a strict RGB P6 stream needs. It is the repo's established format:
  check.sh m6 enforces 2061 and checks/pixels.py does the reference
  comparisons against it (QA-verified in the [checks] session).
- **Suggested tag: `v0.1.0`** — matches the root Cargo.toml
  `[workspace.package] version`, and CHANGELOG.md carries the `## v0.1.0`
  section the release workflow will publish as the GitHub Release notes.
  Not created and not pushed (no tagging in this increment; M8 does it).
- TOOLS.md still describes the bootstrap state ("no Rust code yet", "CI and
  releases are still owed") — stale; the workspace, check.sh and now both
  workflows exist. Left untouched (docs are the curator's).
- [qa] QA-PASS — [devops] CI + release increment (4b92310..dd8ca45) | ./verify.sh -> "PASS: fmt, build, tests, clippy", rc=0; ci.yml (push+pull_request -> ./verify.sh) and release.yml (refs/tags/v*, tag==workspace version, --release --locked, CHANGELOG notes, gh-release) parse as YAML; ran the release.yml tag-match and awk note-extract logic locally with v0.1.0: tag=0.1.0 ver=0.1.0 match-ok, 28-line notes extracted. | Fresh clone at HEAD: cargo build --release --locked rc=0 (7.49s; NOTES says 7.94s — trivial), --help rc=0, headless 300 frames -> P6 64x32 255 PPM 2061 bytes rc=0, bogus ROM path -> one-line error rc=1 — matches NOTES exactly; Cargo.lock diff empty; workspace version 0.1.0 single-sourced; README has Install/Run/keys/headless with the COSMAC map. | check.sh m8 rc=1 failing only "no git tag v0.1.0" — as claimed (tagging deferred to the release increment, by design). GOAL "Done means" met for this increment: CI on push/PR, release workflow, versioned README/CHANGELOG. Note: actionlint not available here; YAML parse + local logic checks used instead.

- [M1] Session 2026-12-11: the gate was already green when this increment opened — no source change was needed, so no new test (TDD applies only to source changes). Evidence: `./verify.sh` -> `== PASS: fmt, build, tests, clippy`, rc=0; `./check.sh m1` -> `m1 ok: verify.sh printed the PASS line`, rc=0. Root `Cargo.toml` has `members = ["chip8-core", "chip8-cli"]`, resolver 2; `Cargo.lock` and all three Cargo.tomls tracked (`git ls-files`); tree clean before starting. CHECKS.md already carries the **verify** (M1) bullet with its seen-failing history (fresh-bootstrap "no Cargo.toml" and a real clippy -D warnings failure), so no new bullet was added. MILESTONE-MET rewritten for M1; the loop checks off the PLAN item.
- [qa] QA-PASS [M1] gate-green increment (commit 543cb3f): | 1. ./verify.sh -> "== PASS: fmt, build, tests, clippy" rc=0; ./check.sh m1 -> "m1 ok: verify.sh printed the PASS line" rc=0 (check.sh m1 really runs verify.sh and greps its output — not a tautology). | 2. Root Cargo.toml has members ["chip8-core","chip8-cli"], resolver 2; git ls-files shows Cargo.lock + all three Cargo.tomls tracked; working tree clean before QA. | 3. DIRECTION's skeleton proof: chip8-cli --headless --frames 300 --screenshot /tmp/opencode/skel.ppm roms/br8kout.ch8 -> rc=0, header P6 64 32, 2061 bytes (13-byte header + 2048 one-byte-per-pixel, the repo's documented format); expanded to RGB and viewed: br8kout brick rows + paddle visible, not blank/garbage. | 4. ACCEPTANCE M1 met by real output; M2-M8 out of this increment's scope, no TUI/CLI feature newly claimed (none to exercise in tmux). Bookkeeping slip: PLAN.md [M1] item still unchecked `- [ ]` (NOTES says the loop checks it off) — not a rejection reason.
- [M2] Session 2026-12-11: gate already green at open — no source change needed, so no new test (TDD applies only to source changes). Evidence: `./verify.sh` -> `== PASS: fmt, build, tests, clippy` rc=0; `./check.sh m2` -> `m2 ok: list (all ROMs, title+how-to), arrows, Enter, Esc/q, cursor shown, echo on, prompt back` rc=0 (full output in `.git/openloop-evidence/m2.txt`). Trust check: the m2 pty target asserts real content (every roms/*.ch8 with title+how-to, half-block pixels after Enter, `?25h` + tty echo after quit) and was seen failing rc=1 (`FAIL: timeout waiting for b'Up/Down move, Enter plays, Esc or q quits'`) when checks/tui_pty.py was pointed at a stub binary with no list — not a tautology. CHECKS.md gained the **rom-list-pty** bullet; MILESTONE-MET rewritten for M2; PLAN.md left for the loop. Dead end: none — LESSONS' note that the pty check caught the Up/Down fall-through bug already gave confidence; no TUI edits were required.
- [qa] QA-PASS [M2] ROM list (commit cc339da) | ./verify.sh -> "== PASS: fmt, build, tests, clippy" rc=0; ./check.sh m2 -> "m2 ok: list (all ROMs, title+how-to), arrows, Enter, Esc/q, cursor shown, echo on, prompt back" rc=0 — matches NOTES/MILESTONE-MET. | checks/tui_pty.py inspected: not a tautology — compares the list against roms/ directory contents, asserts the hint line, half-block pixels after Enter, ?25h + tty echo after quit. | Live tmux (100x40, real keys): chip8-cli no args owns the whole screen, all 9 ROMs with title + how-to line, ">" starts on Chip-8 Logo; Down moves ">" to IBM Logo; Enter shows half-block game pixels + status "1 2 3 4 Q W E R A S D F Z X C V  P pause  Esc back/quit"; Esc returns to the list; Esc/q quits to a clean prompt and `echo ok` prints ok. | ACCEPTANCE M2 met by real output. Notes: the "seen failing on a stub" claim is historical (not re-runnable without editing project files) but the check logic is demonstrably real; br8kout/danm8ku how-to lines wrap at 100 cols (cosmetic).
- [M3] Session 2026-12-11: br8kout already plays correctly in the skeleton implementation — no source change was needed, so no new test (TDD applies only to source changes). Evidence: `./verify.sh` -> `== PASS: fmt, build, tests, clippy` rc=0; `./check.sh m3` -> `m3 ok: paddle A/D slide (30->18/42), ball bounced (3 reversals), bricks 288->162` rc=0 (full output in `.git/openloop-evidence/m3.txt`). Trust check: the m3 target asserts real pixel facts (paddle min-x slides >=6 px with A and D held from frame 100, ball spans >=8 x / >=6 y with >=2 reversals, brick field rows 0-15 loses >=20 px between f200 and f900) and was seen failing rc=1 (`FAIL: m3: no paddle pixels found`) when a copy of checks/pixels.py was pointed at a stub binary writing a blank 2061-byte PPM. Pty demo (reusing checks/tui_pty.py's Pty helper, /tmp/opencode/br8kout_pty.py): launched the real binary in a pty, moved Down to br8kout, Enter -> game view with 295 half-block chars in the newest redraw and the `P pause  Esc back/quit` status line, Esc back to the list, q quit — `PTY demo OK` rc=0. CHECKS.md gained the **br8kout-play** bullet; MILESTONE-MET rewritten for M3; PLAN.md left for the loop.
- [qa] reopened "[M3] Br8kout plays: `chip8-cli roms/br8kout.ch8` shows the game filling": QA failed: contradiction: GOAL success #1 / ACCEPTANCE M3 / PLAN [M3] require "the score changes" for Br8kout, but the ROM has no score display: chip8Archive programs.json howto names only "Keys 7 and 9 slide the paddle. Clear the bricks...", the reference breakout.gif (frame 0) shows bricks/ball/paddle only, and our own f900 frame's lit pixels are exactly bricks(162)+ball(1)+paddle(6) with no digit region; the TUI status line shows only keys + "P pause  Esc back/quit". The asked-for behaviour does not exist in the ROM; lead rules. | Everything else claimed is real: ./verify.sh -> "== PASS: fmt, build, tests, clippy" rc=0; ./check.sh m3 -> "m3 ok: paddle A/D slide (30->18/42), ball bounced (3 reversals), bricks 288->162" rc=0 (exact match); live tmux (100x40): `./target/debug/chip8-cli roms/br8kout.ch8` owns the screen, 64x32 picture centred at col 18 (every row same start column, no staircase), bricks clear and ball moves between captures, paddle slides with a/d, P shows PAUSED, Esc->list, Esc->clean prompt, `echo ok` prints ok. | Note (not a reject reason): the paused TUI frame matches no headless frame for N in 0..400 (min 100/1024 px mismatches), so the headless m3 numbers do not literally describe a live session's state; the user-visible behaviours were nonetheless confirmed live.
- [openloop] attempt 1 on "[M3] Br8kout plays: `chip8-cli roms/br8kout.ch8` shows the game filling" failed: the session kept only notes or plan edits, no code or test change
- [M3] Session 2026-12-11 (rework of the acceptance area): GOAL.md success #1 rewritten per the 2026-12-11 ruling — "the score changes" dropped, replaced by the observable behaviour (paddle A/D slide, ball bounces off walls/paddle/bricks, bricks disappear, brisk at 7 inst/frame, no score required). ACCEPTANCE.md M3 and check.sh m3 (checks/pixels.py m3) already stated that behaviour and never asserted a score, so they needed no change; the only file that still demanded the unsourcable was GOAL.md. TDD: new `chip8-cli/tests/acceptance_alignment.rs` (3 tests pinning GOAL item 1, ACCEPTANCE M3 and check.sh m3 wording) was red first — `cargo test -p chip8-cli --test acceptance_alignment` -> `goal_success_1_drops_the_score_and_names_the_behaviour ... FAILED` on the old GOAL.md, then 3 passed after the edit; CHECKS.md gained the **acceptance-alignment** bullet. Evidence: `$ ./check.sh m3 && ! grep -q 'score changes' GOAL.md` -> `m3 ok: paddle A/D slide (30->18/42), ball bounced (3 reversals), bricks 288->162`, rc=0; `./verify.sh` -> `== PASS: fmt, build, tests, clippy`. Note: DIRECTION.md says "GOAL.md itself is not editable" but the PLAN [M3] item and its check (`! grep -q 'score changes' GOAL.md`) explicitly require the GOAL.md edit — followed the item/check; the ruling text is kept inside the new item so the history stays visible.
- [qa] QA-PASS [M3 acceptance-area rework, 687e104+8e494ef] — claims true, goal met. | 1. ./verify.sh -> "== PASS: fmt, build, tests, clippy" rc=0; ./check.sh m3 -> "m3 ok: paddle A/D slide (30->18/42), ball bounced (3 reversals), bricks 288->162" rc=0; item check `./check.sh m3 && ! grep -q 'score changes' GOAL.md` rc=0 — matches NOTES/MILESTONE-MET exactly. | 2. cargo test -p chip8-cli --test acceptance_alignment -> 3 passed; red-first claim verified: /tmp copy with pre-ruling GOAL.md (git show 687e104^:GOAL.md) -> goal_success_1_drops_the_score_and_names_the_behaviour FAILED (1 failed, 2 passed). GOAL diff drops "score changes" and names paddle A/D, ball bounce, bricks, brisk, 7 inst/frame; pixels.py m3 asserts paddle/ball/bricks and never a score. | 3. Live tmux 100x40: game owns whole screen, 64x32 picture at col 24 on every row (no staircase), bricks+ball+paddle, status "A D   P pause  Esc back/quit", P -> PAUSED, d slides paddle right (col 49->65) and a left (49->29, other session), Esc -> 9-ROM list, q -> clean prompt, `echo ok` prints ok. Headless 300-frame PPM viewed via openloop png: brick field with cleared gaps + paddle bar, correct breakout picture, not blank/garbage. | Notes (not rejects): PLAN [M3] still `- [ ]` (loop checks it off); live paddle direction was noisy across sessions (ball-loss wait state, ball-on-paddle compositing) though both directions confirmed live and headless; DIRECTION's "GOAL.md itself is not editable" line conflicts with the item check — author followed the item/check and recorded the tension in NOTES.

- [ux] Blind MVP play 2026-12-11 (tmux 100x40 + 140x40, real keys; evidence .git/openloop-evidence/ux01-ux35): played the real frontend blind (GOAL/README/--help only; NOTES/PLAN/DIRECTION/source read only after playing). M2 met-by-proxy / weak-by-play: all 9 ROMs list with title+how-to, arrows/Enter/Esc/q work, `echo ok` prints after quit — but at 100 cols the Br8kout/Danm8ku how-to lines truncate mid-sentence (stray "." fragment on the next row) and the footer hint drops its first characters at 100 AND 140 cols (od -c: "a Up/Down move..." / "  Up/Down move...") — worse than the "cosmetic wrap" the M2 QA noted. M3 behaviours met (paddle A/D slide, ball bounces off walls/paddle/bricks, bricks clear, P -> PAUSED, ~60 fps, Logo TUI == headless 0 px diff) but TUI play is broken: terminals send no key-release so the frontend holds keys forever — a single 'd' tap slides the paddle ~40 px/s continuously for 8+ s, wrapping at the edges (ux35: 30-35 -> 50-55 -> 10-15 -> 30-35 ... over 8 s with no further input) — the player cannot stop or place it; the M3 QA saw "paddle slides with a/d" but not that a tap never stops. Same root makes 6-keypad dead in the TUI: its idle blink (2x2 block, lit px alternating 328/324) freezes to constant 328 on the first tap (ux30/kpF), and headless --keys press+release shows the ROM only responds to 1/2/3 anyway (keys 4-v change 0-4 px) — a ROM-side limit to weigh in M5. M4 cannot-tell: title ok, both Space and '1' start the game, bullets animate (~370 chars/0.5 s), but WASD movement is not isolable (a vs d differ only 12 px headless) and hit-and-wait was not seen in 15 s. M6 met: missing/corrupt/text ROM -> one-line error, exit 1, no panic; --keys hex rejected with the keypad-map hint; headless writes a valid P6 64x32 PPM. M7 met: Esc game -> list, Esc list -> quit, `echo ok` works; the exit prompt returns mid-screen (row 24) — cosmetic. Gaps worst-first: 1) keys held forever / no release synthesis (br8kout unplayable precisely; Keypad ROM appears dead); 2) narrow-width list truncation + garbled footer hint; 3) ball loss = silent restart, no player feedback. Minor: the list selection persists across games (mis-navigated twice); exit prompt mid-screen.
- [qa] reopened "[ux] MVP user test: a tester, blind to the author's notes, runs the real": QA failed: QA-FAIL [ux] MVP user test (commit a6121f9): the item's deliverable is missing — it requires the verdict+findings in UX1.md and check 'test -s UX1.md && grep -q "verdict: PASS" UX1.md'; UX1.md does not exist, no verdict appears anywhere (grep -rn verdict matches only PLAN.md item text), and the check command fails. Findings were written to NOTES.md instead; the play itself is real (149 ux* evidence files; I reproduced live in tmux 100x40: 100-col how-to truncation + footer 'a Up/Down move...', one 'd' tap -> paddle keeps sliding 30+ s with zero input while headless no-keys keeps the paddle static at px 30-35, 6-keypad unresponsive to a tap, M6 one-line errors exit 1, M7 Esc/quit + 'echo ok' clean) — so the 3 fix items are justified, but the increment must still produce UX1.md with an explicit verdict line for the item to be met.
- [fix: List + fix: keys + UX1 deliverable] Session 2026-12-11: (1) List fix — `elide()` cuts descriptions at a word boundary with "…" and the footer prints whole at column 0; gotcha: a row printed at col 2 ends at col 18+howto, so the budget is `w - 19`, not `w - 18` (the first attempt still wrapped Br8kout's 82-char how-to at exactly 100 cols). Evidence: `python3 checks/narrow_list.py` -> `narrow-list ok: 100x40 footer whole at col 0, no stray fragment rows, every description intact or cleanly elided` rc=0; tmux 100x40/140x40 captures in `.git/openloop-evidence/narrow-list.txt`; seen red first on the pre-fix binary (`FAIL: footer hint is not whole ... [a Up/Down move, ...]`). (2) Keys fix — play_game synthesises the release: a key stays down 150 ms after its last press event, auto-repeat refreshes it (tap nudges, hold slides). Evidence: `python3 checks/tui_tap.py` -> `tap ok: br8kout 'd' tap nudges then stops within ~0.5 s; 6-keypad keeps animating after a tap` rc=0 (3 runs, stable); tmux 100x40: paddle 30 -> 38 on one 'd' tap, static at t+0.5/0.8/1.5 s; 6-keypad menu -> grid on a '1' tap (`.git/openloop-evidence/tap.txt`); seen red first (`the paddle kept sliding with no further input: (30, 35) -> (50, 55) -> (18, 23)`; `the 6-keypad view froze after a tap`). Dead ends: the first tap test sampled too early — br8kout has a ~60-frame (1.0 s) brick intro during which the paddle does not move; mid-game onset is immediate (0.1 s). The 6-keypad grid is static once drawn, so "responds to a tap" is the menu->grid transition, not continuous animation. capture-pane coords are screen columns — the game image starts at col x0=18 at 100 cols; subtract for ROM pixel columns. (3) UX1.md written (QA's missing deliverable): `test -s UX1.md && grep -q 'verdict: PASS' UX1.md` rc=0 — verdict PASS with findings; finding 3 (ball-loss feedback) stays an open fix item. `./verify.sh` -> `== PASS: fmt, build, tests, clippy` rc=0; m2/m3/m7 re-run green after the TUI changes.
- [qa] QA-PASS fix: List (narrow widths) + fix: keys + UX1 deliverable (5186d42..979e6ac) | ./verify.sh -> "== PASS: fmt, build, tests, clippy" rc=0; checks/narrow_list.py -> "narrow-list ok: 100x40 footer whole at col 0, no stray fragment rows, every description intact or cleanly elided" rc=0; checks/tui_tap.py -> "tap ok: br8kout 'd' tap nudges then stops within ~0.5 s; 6-keypad keeps animating after a tap" rc=0; test -s UX1.md && grep -q 'verdict: PASS' UX1.md rc=0; ./check.sh m2/m3/m7 -> all "ok" (list, paddle/ball/bricks, navigation) — matches NOTES/MILESTONE-MET exactly. | Live tmux 100x40 (session 'qaui'; name 'ui' was stolen mid-run by a concurrent cavechip-8 loop sharing the tmux server, so I used a unique name): list owns the whole screen, 9 ROMs title+how-to, Br8kout/Danm8ku cleanly elided with "…" (rows ≤97 cols, no wrap, no stray fragments), footer "Up/Down move, Enter plays, Esc or q quits" whole at col 0; Down x7 -> Br8kout, Enter -> bricks aligned (every row same start col, no staircase) + ball + paddle + status; one 'd' tap nudged then held paddle col 56->56 over 3.5 s, five rapid presses slid 56->64 (tap/hold both real); Esc -> list, q -> clean prompt, `echo ok` prints ok. Goal met: the observed 100-col truncation/footer garble from UX1 is gone and keys no longer latch. | Notes (not rejects): red-first "seen on pre-fix binary" claims are historical and not re-runnable without editing project files, but the checks inspect real tmux screens so they are not tautologies; stale target/release/chip8-cli (12:38) predates the fix and shows the old filename list — checks use target/debug (current); tui_tap.py leaked 3 orphaned chip8-cli processes (no tty) after its runs — hygiene only.
- [fix: keys — check hardening] Session 2026-12-11: the keys fix itself was already committed (e79e76d, QA-passed), but its ground-truth check was deterministically RED on the fixed binary and the gate flaky: single-sample paddle detection misreads the transient ball-adjacent frame (bottom row = 7 blocks; probe showed `▀▀▀▀▀▀▀` at cols 33-39 while the paddle held (34,39) — the check scored it "(34, 39) -> (33, 38) kept sliding"). Root of the system-wide flakiness found too: `Pty.close()` killed only bash, orphaning the chip8-cli child — 31 no-tty spinners had piled up to load average 31, which is what made the 1.5 s tmux sleeps miss. Rework (one step, whole functions): tui_tap.py detection is now a stability filter (`StableRun`: report a paddle position only after 5 consecutive identical reads; a sliding paddle never stabilises, so the held-key failure still fails) with a `--self-test` mode on synthetic frames; tui_pty.py spawns bash in its own session and kills the whole group on close; `CHIP8_TUI_BIN` env override added so a check can run against another build. TDD: new `chip8-cli/tests/tap_detection.rs` red first (no --self-test mode existed), green after; the self-test itself was seen failing its own case first (`transient ball-adjacent misread is filtered out: got None, want (30, 35)` — one feed short of the streak). Evidence: `python3 checks/tui_tap.py` -> `tap ok: br8kout 'd' tap nudges then stops within ~0.5 s; 6-keypad keeps animating after a tap` rc=0 (4 runs, 0 orphans before/after); pre-fix red: `CHIP8_TUI_BIN=/tmp/opencode/prefix-wt/target/debug/chip8-cli python3 checks/tui_tap.py` -> `FAIL: br8kout tap: the paddle kept sliding with no further input: (30, 35) -> (14, 19) -> (42, 47) (keys held forever)` rc=1 (worktree at 5186d42 = commit before the keys fix); `./verify.sh` -> `== PASS: fmt, build, tests, clippy` rc=0; m2/m3/m7 all ok. CHECKS.md: tap-release bullet updated + new **tap-detection-self-test** bullet; `.git/openloop-evidence/tap.txt` rewritten with these runs. Dead ends / watch: br8kout ball-loss silently restarts the game (UX1 finding 3, still an open fix item) — a restart landing exactly between the check's p1/p2 samples would reset the paddle and could read as a false "kept sliding"; not observed in 9 runs (QA 3 + this session 6), and the deterministic ball trajectory keeps the window clear, but it is the residual flake source to watch. The pts/1 `chip8-cli ./roms/br8kout.ch8` process belongs to a live session — left running; the 31+17 no-tty orphans were killed.
