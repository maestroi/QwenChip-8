# DIRECTION.md — lead's note (read first every session)

**Focus:** the top unchecked item — the 6-keypad TUI multi-key tap fix: make
every tap's synthesised release reach the ROM so taps 1-4 each change the screen
in the real frontend (QA: 24/24 taps dead after the first menu->grid tap; headless
press+release works). First extend `checks/tui_tap.py` to multi-key taps and see it
red on the current binary, then fix; proof: `python3 checks/tui_tap.py` shows each
tap changing the screen, and `./check.sh m5` stays green (no core regression).

**Parked:** the danm8ku space/Enter fix and the `[ux]` re-check queue behind it (same
TUI input area; the re-check must follow BOTH fixes), then the Phase 4 [ux] Deepening
and the M8 tagging increment (m8's tag failure is by design until [M8] lands). No new
fix:/re-verify:/[ux] items may be added while the two unchecked fix items stand.

**Watch:** both open fixes are TUI key-delivery gaps rooted in the 150 ms auto-release
synthesis — the headless m5 keypad-grid passes while the TUI still drops multi-key
taps, so attack the 6-keypad delivery first (QA's worst gap). The self-golden pattern
is closed; keep new checks external. m8 still fails only on the missing tag —
expected, not a regression.

**Rulings:**
- The skeleton check (exit 0 + `P6 64 32` header) is weak by design (file-exists class); behavioural proof lives in M3/M5 — noted in CHECKS.md, no strengthening increment added now since M3/M5 already carry it.
- M3 "score changes" ruled out (2026-12-11): br8kout has no score display — QA verified against the ROM, chip8Archive programs.json and the reference gif; GOAL success #1's clause cannot be literally met, so M3's observable meaning (paddle A/D slide, ball bounce, bricks clear, brisk motion) is the goal; the [M3] item and ACCEPTANCE M3 are rewritten accordingly and proof stays `./check.sh m3` (which never asserted a score). GOAL.md itself is not editable, so the ruling lives here and in ACCEPTANCE/PLAN.
- `./check.sh m8` failing on `no git tag v0.1.0 matching the Cargo.toml version` is by design (LESSONS.md): the unchecked `[M8]` item is the fix (real tag, end-to-end proof); no fix: item added — skip rule, an equivalent unchecked line exists. Re-confirmed again today: m8 fails only on the tag; m1-m7 all rc=0.
- QA's paused-TUI-vs-headless frame mismatch for M3: not a rejection reason and not a fix item — recorded under Watch; the TUI was confirmed live in tmux for M3.
- T2 ruling (2026-12-11, human ticket wins): NOTES/LESSONS's "2061 bytes is the repo's documented format" does not stand — GOAL.md says "Netpbm PPM" and a P6 header with 1-byte pixels is invalid (readers reject it). check.sh m6's 2061 pin was a golden of our own wrong output: the T2 increment replaced it with a real-reader assertion; landed and verified.
- Urgent-ticket precedence ruling (2026-12-11): T1/T2 sit above the "at most one new fix: item while none unchecked" rule — urgent user tickets go above all other unchecked work. Still stands as precedent for future urgent tickets.
- ACCEPTANCE.md's "CHIP-8 ROMs load at 0x0000" corrected to 0x200 (LESSONS-verified: br8kout's leading `JP 0x29F` only lands on code at 0x200; chip8-core documents 0x200).
- T1/T2 closed (2026-12-11): each ticket's check ran once — `./check.sh m4` -> `m4 ok: title vs danm8ku.8o bitmap mismatches=0` and `identify` -> `PPM 64x32 ... 6157B` rc=0 + `./check.sh m6` ok — both tickets marked `- [x]` in TICKETS.md; the two [x] fix items in PLAN.md stay for the archive.
- `[ux] MVP user test` marked `- [x]`: its check `test -s UX1.md && grep -q 'verdict: PASS' UX1.md` was re-run rc=0 and QA-PASS is on record; the gaps it found live on as the two open fix: items and the [ux] re-check.
- 2026-12-11 17:32 lead run: no new fix:/re-verify:/[ux] increment added — two fix items (6-keypad multi-key tap, danm8ku space/Enter) and the [ux] re-check are already open, so the finish-those-first rule blocks new ones; m8's tag failure is covered by the unchecked [M8] item (no duplicate). The 6-keypad fix is confirmed still open (the earlier increment landed no commit; tree clean, binary current with T1+T2) and stays the top focus. CHECKS.md gained a weak note: tap-release proves only a single tap, so it passes while multi-key 6-keypad taps are dead — the fix must extend it and be seen red first. No ratchet/strengthening/rename increments needed: no self-golden pin, no weak-only milestone, evidence already named per check. PLAN.md unchanged this run.