# UX1.md — MVP user test: blind play report and verdict

verdict: PASS

## How the play was run

2026-12-11, tmux 100x40 and 140x40 with real key bytes, blind to the author's
notes (GOAL.md, README.md and `--help` only before playing; NOTES/PLAN/source
read only after). 149 ux* evidence files in `.git/openloop-evidence/`. QA
re-checked the play live in tmux and confirmed it real (the three findings
below became `- [ ] fix:` items in PLAN.md); this increment then fixed and
verified findings 1 and 2, the two defects QA reproduced.

## What a person does and sees

- **List (M2):** all 9 ROMs in `roms/` with title + one-line how-to; arrows
  move the selection, Enter starts a game, Esc/q quits leaving the terminal
  exactly as before (`echo ok` prints after quit).
- **br8kout (M3):** the 64x32 picture fills 64 columns x 16 half-block rows
  plus the status line, centred; the paddle slides with A and D, the ball
  bounces off walls/paddle/bricks, bricks clear, P shows PAUSED, motion is
  brisk at 7 instructions per frame.
- **Headless contract (M6):** a valid run exits 0 and writes a `P6 64 32` PPM;
  a missing/empty/corrupt ROM gives one `chip8-cli:`-prefixed line, exit 1,
  never a panic.
- **Navigation (M7):** Esc in a game returns to the list, Esc in the list
  quits; the terminal is clean after both.

## Findings (each became a `- [ ] fix:` item in PLAN.md)

1. **TUI holds keys forever (fatal).** Terminals send no key-release, so one
   'd' tap slid the paddle continuously (QA measured 30+ s with zero input;
   the play measured 8+ s with edge wrapping), and 6-keypad's view froze on
   the first tap. — **FIXED and verified in this increment:** the TUI now
   synthesises the release — a key stays down 150 ms after its last press
   event, and terminal auto-repeat (a real hold) refreshes it, so a tap
   nudges and a hold slides. Verified: `python3 checks/tui_tap.py` ->
   `tap ok: br8kout 'd' tap nudges then stops within ~0.5 s; 6-keypad keeps
   animating after a tap` (rc=0; the same check was red on the pre-fix
   binary: `the paddle kept sliding with no further input: (30, 35) ->
   (50, 55) -> (18, 23)`). tmux 100x40, one 'd' tap: paddle 30 -> 38 then
   static at t+0.5/0.8/1.5 s; one '1' tap at 6-keypad: menu -> grid (the ROM
   got its release). Evidence: `.git/openloop-evidence/tap.txt`.
2. **List unreadable at narrow widths.** At 100 cols the Br8kout/Danm8ku
   how-to lines truncated mid-sentence (a stray "." fragment on the next row)
   and the wrapped fragment garbled the footer hint ("a Up/Down move..."). —
   **FIXED and verified in this increment:** descriptions elide cleanly at a
   word boundary with an ellipsis, and the footer prints whole at column 0,
   beginning with its first key name. Verified: `python3 checks/narrow_list.py`
   -> `narrow-list ok: 100x40 footer whole at col 0, no stray fragment rows,
   every description intact or cleanly elided` (rc=0; red on the pre-fix
   binary: `FAIL: footer hint is not whole ... [a Up/Down move, Enter plays,
   Esc or q quits]`). tmux 100x40 and 140x40 captures in
   `.git/openloop-evidence/narrow-list.txt`.
3. **Losing the ball gives no feedback (minor).** The screen clears and the
   bricks silently redraw — the game restarts and stays playable, but the
   player is not told the ball was lost. — **OPEN** `- [ ] fix:` item; not
   fixed in this increment.

Minor notes from the play: the list selection persists across games (the
tester mis-navigated twice); the exit prompt returns mid-screen (cosmetic).

## Verdict rationale

Findings 1 and 2 — the defects QA reproduced live — are fixed and verified by
commands and tmux captures above (both checks were seen failing on the pre-fix
binary first). What remains is finding 3, a minor indication gap that stays a
tracked fix item, as this play's design routes weak points. A person opening
the product gets a discoverable, readable list, brisk readable motion, a paddle
a tap places precisely, and a terminal that is clean in and out — the MVP
experience passes.