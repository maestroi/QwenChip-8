# DIRECTION.md — lead's note (read first every session)

**Focus:** the two urgent tickets, nothing else. T1: make chip8-core's FX55/FX65
advance I by x+1 (Octo default; lib.rs ~362-370 leaves I unchanged) and turn the
m4 title assertion into a compare against the danm8ku.8o title bitmap — proof:
`./check.sh m4` with title mismatches=0 (red now). T2: write a real P6 PPM so
`identify` opens `--screenshot` output and replace check.sh m6's 2061-byte pin —
proof: `./target/debug/chip8-cli --headless --frames 60 --screenshot
/tmp/opencode/x.ppm roms/br8kout.ch8 && identify /tmp/opencode/x.ppm` rc=0 and
`./check.sh m6` green on the real-reader contract.

**Parked:** the 6-keypad tap fix, the danm8ku space/Enter fix, the [ux] re-checks
and all Phase 4/5 items (M4-M8, polish) — they queue behind the two urgent
tickets; the m8 tag work stays parked by design (the [M8] item carries it).

**Watch:** two checks went green while the real product was wrong — m4's
self-counted "title 345px" (border alone reaches it) hid T1's missing logo, and
m6's self-pinned 2061-byte size hid T2's invalid PPM. Self-recorded goldens hide
bugs; compare against external references (danm8ku.8o bitmap, a real image
reader). Doc wording has been wrong three times (ROM address, shift quirks,
score) — verify against the ROM before trusting a file.

**Rulings:**
- The skeleton check (exit 0 + `P6 64 32` header) is weak by design (file-exists class); behavioural proof lives in M3/M5 — noted in CHECKS.md, no strengthening increment added now since M3/M5 already carry it.
- M3 "score changes" ruled out (2026-12-11): br8kout has no score display — QA verified against the ROM, chip8Archive programs.json and the reference gif; GOAL success #1's clause cannot be literally met, so M3's observable meaning (paddle A/D slide, ball bounce, bricks clear, brisk motion) is the goal; the [M3] item and ACCEPTANCE M3 are rewritten accordingly and proof stays `./check.sh m3` (which never asserted a score). GOAL.md itself is not editable, so the ruling lives here and in ACCEPTANCE/PLAN.
- `./check.sh m8` failing on `no git tag v0.1.0 matching the Cargo.toml version` is by design (LESSONS.md): the unchecked `[M8]` item is the fix (real tag, end-to-end proof); no fix: item added — skip rule, an equivalent unchecked line exists. Re-confirmed today: m8 rc=1 fails only on the tag; m1-m7 all rc=0.
- Lead run 2026-12-11: `./verify.sh`, `./check.sh m2/m3/m4/m5/m6/m7` all rc=0 (m5: ibm/corax+/flags `mismatches=0` vs the fetched references, keypad grid all 16 boxes) — no failing check anywhere except m8's tag; CHECKS.md gained danm8ku-play (M4), headless-contract (M6), navigation-pty (M7) bullets.
- QA's paused-TUI-vs-headless frame mismatch for M3: not a rejection reason and not a fix item — recorded under Watch; the TUI was confirmed live in tmux for M3.
- Dropped earlier rulings that no longer apply: the fresh-bootstrap "no Cargo.toml" failure, the "[skeleton] is the wiring increment" note, "no ROM/reference check can run today", and "CHECKS.md has zero passing bullets" — the bootstrap, skeleton and harness all landed and every ROM/reference check ran green today.
- T2 ruling (2026-12-11, human ticket wins): NOTES/LESSONS's "2061 bytes is the repo's documented format" does not stand — GOAL.md says "Netpbm PPM" and a P6 header with 1-byte pixels is invalid (readers reject it). check.sh m6's 2061 pin is a golden of our own wrong output: the T2 increment replaces it with a real-reader assertion, it is not kept.
- Urgent-ticket precedence ruling (2026-12-11): T1/T2 sit above the "at most one new fix: item while none unchecked" rule — urgent user tickets go above all other unchecked work. T1 is a new fix: item at the top; T2 is merged into the existing unchecked PPM fix item (duplicate merge, tagged `(T2)`) rather than duplicated.
- m4 "title 345px" ruled a weak self-golden (border alone passes it): the T1 increment converts it to a ratchet against the danm8ku.8o title bitmap — mismatches may not grow, 0 when the FX55/FX65 fix lands; noted in CHECKS.md.
- ACCEPTANCE.md's "CHIP-8 ROMs load at 0x0000" corrected to 0x200 (LESSONS-verified: br8kout's leading `JP 0x29F` only lands on code at 0x200; chip8-core documents 0x200) — ACCEPTANCE.md edited this run.
