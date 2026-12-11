# DIRECTION.md — lead's note (read first every session)

**Focus:** close `[M3]` in PLAN.md. The score contradiction is ruled (br8kout has
no score display; M3 means paddle A/D slide, ball bounce, bricks clear, brisk
motion) and `./check.sh m3` passed today (rc=0: `paddle A/D slide (30->18/42),
ball bounced (3 reversals), bricks 288->162`) — run that one command, see the
real output, close the item. M4/M5/M6/M7 checks also all passed 2026-12-11, so
those items close the same quick way; the real remaining work is the [ux] user
tests (UX1/UX2/UX3) and M8 — the one red check, `./check.sh m8`, fails only on
the missing `v0.1.0` tag.

**Parked:** exact-conformance polish and the non-goal ROMs (5-quirks,
1-chip8-logo, 7-beep) — no check is red anywhere else; starting them early buys
nothing while [ux] plays and the M8 tag are open.

**Watch:** doc wording has now been wrong three times (ROM load address, shift
quirks, br8kout "score changes") — when GOAL/ACCEPTANCE text and the ROM
disagree, verify against the ROM before wiring, then rule and record it. QA also
noted the paused TUI frame matches no headless frame for N≤400 (TUI paces in
real time); not a failure — revisit only if a user-visible inconsistency appears.

**Rulings:**
- The skeleton check (exit 0 + `P6 64 32` header) is weak by design (file-exists class); behavioural proof lives in M3/M5 — noted in CHECKS.md, no strengthening increment added now since M3/M5 already carry it.
- M3 "score changes" ruled out (2026-12-11): br8kout has no score display — QA verified against the ROM, chip8Archive programs.json and the reference gif; GOAL success #1's clause cannot be literally met, so M3's observable meaning (paddle A/D slide, ball bounce, bricks clear, brisk motion) is the goal; the [M3] item and ACCEPTANCE M3 are rewritten accordingly and proof stays `./check.sh m3` (which never asserted a score). GOAL.md itself is not editable, so the ruling lives here and in ACCEPTANCE/PLAN.
- `./check.sh m8` failing on `no git tag v0.1.0 matching the Cargo.toml version` is by design (LESSONS.md): the unchecked `[M8]` item is the fix (real tag, end-to-end proof); no fix: item added — skip rule, an equivalent unchecked line exists.
- Lead run 2026-12-11: `./verify.sh`, `./check.sh m2/m3/m4/m5/m6/m7` all rc=0 (m5: ibm/corax+/flags `mismatches=0` vs the fetched references, keypad grid all 16 boxes) — no failing check anywhere except m8's tag; CHECKS.md gained danm8ku-play (M4), headless-contract (M6), navigation-pty (M7) bullets.
- QA's paused-TUI-vs-headless frame mismatch for M3: not a rejection reason and not a fix item — recorded under Watch; the TUI was confirmed live in tmux for M3.
- Dropped earlier rulings that no longer apply: the fresh-bootstrap "no Cargo.toml" failure, the "[skeleton] is the wiring increment" note, "no ROM/reference check can run today", and "CHECKS.md has zero passing bullets" — the bootstrap, skeleton and harness all landed and every ROM/reference check ran green today.
