# DIRECTION.md — lead's note (read first every session)

**Focus:** the top unchecked item — the 6-keypad TUI tap fix: make the
synthesised release reach the ROM for every tap so 6-keypad responds to taps
1-4 in the real frontend (QA: 24/24 taps dead after the first menu->grid tap,
while headless press+release responds). First extend `checks/tui_tap.py` to
multi-key taps and see it red on the current binary, then fix; proof:
`python3 checks/tui_tap.py` shows each tap changing the screen, and
`./check.sh m5` stays green (no core regression).

**Parked:** the danm8ku space/Enter fix and the [ux] re-check item queue behind
it (same TUI input area; the re-check must follow BOTH fixes), then the Phase 4
[ux] Deepening test and the M8 tagging increment (m8's tag failure is by design
until [M8] lands). No new fix:/re-verify:/[ux] items may be added while the two
unchecked fix items stand.

**Watch:** both open fixes are TUI key-delivery issues rooted in the 150 ms
auto-release synthesis — attack the 6-keypad one first, it is the QA "worst
gap". The self-golden pattern is closed (m4 now compares the danm8ku.8o
bitmap, m6 uses a real reader); keep new checks external. m8 still fails only
on the missing tag — expected, not a regression.

**Rulings:**
- The skeleton check (exit 0 + `P6 64 32` header) is weak by design (file-exists class); behavioural proof lives in M3/M5 — noted in CHECKS.md, no strengthening increment added now since M3/M5 already carry it.
- M3 "score changes" ruled out (2026-12-11): br8kout has no score display — QA verified against the ROM, chip8Archive programs.json and the reference gif; GOAL success #1's clause cannot be literally met, so M3's observable meaning (paddle A/D slide, ball bounce, bricks clear, brisk motion) is the goal; the [M3] item and ACCEPTANCE M3 are rewritten accordingly and proof stays `./check.sh m3` (which never asserted a score). GOAL.md itself is not editable, so the ruling lives here and in ACCEPTANCE/PLAN.
- `./check.sh m8` failing on `no git tag v0.1.0 matching the Cargo.toml version` is by design (LESSONS.md): the unchecked `[M8]` item is the fix (real tag, end-to-end proof); no fix: item added — skip rule, an equivalent unchecked line exists. Re-confirmed again today: m8 fails only on the tag; m1-m7 all rc=0.
- QA's paused-TUI-vs-headless frame mismatch for M3: not a rejection reason and not a fix item — recorded under Watch; the TUI was confirmed live in tmux for M3.
- T2 ruling (2026-12-11, human ticket wins): NOTES/LESSONS's "2061 bytes is the repo's documented format" does not stand — GOAL.md says "Netpbm PPM" and a P6 header with 1-byte pixels is invalid (readers reject it). check.sh m6's 2061 pin was a golden of our own wrong output: the T2 increment replaced it with a real-reader assertion; landed and verified.
- Urgent-ticket precedence ruling (2026-12-11): T1/T2 sit above the "at most one new fix: item while none unchecked" rule — urgent user tickets go above all other unchecked work. Still stands as precedent for future urgent tickets.
- ACCEPTANCE.md's "CHIP-8 ROMs load at 0x0000" corrected to 0x200 (LESSONS-verified: br8kout's leading `JP 0x29F` only lands on code at 0x200; chip8-core documents 0x200).
- T1/T2 closed this run (2026-12-11): each ticket's check ran once — `./check.sh m4` -> `m4 ok: title vs danm8ku.8o bitmap mismatches=0` and `identify` -> `PPM 64x32 ... 6157B` rc=0 + `./check.sh m6` ok — both tickets marked `- [x]` in TICKETS.md; the two [x] fix items in PLAN.md stay for the archive.
- `[ux] MVP user test` marked `- [x]` this run: its check `test -s UX1.md && grep -q 'verdict: PASS' UX1.md` was re-run rc=0 and QA-PASS is on record; the gaps it found live on as the two open fix: items and the [ux] re-check.
- Dropped rulings that no longer apply: the old Focus on T1/T2 (both closed), the m4 ratchet-conversion ruling (the conversion landed), and the previous all-green run record (superseded by this run's fresh m1-m8 evidence).
