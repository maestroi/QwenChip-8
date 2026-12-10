# Interventions

Everything done to this project from outside the loop (by a human or by Claude Code). Project code is written only by the model; this file lists the rest so the result can be judged honestly. One line per change: date, who, what, why.

## Run 2 (restart from scratch, 2026-12-09)
Starting state: `GOAL.md`, `.gitignore`, `roms/` (Timendus test suite 1-7, GPL-3.0; Br8kout and Danm8ku, CC0) with `roms/LICENSES.md`. Nothing else. Run 1 is kept as git tag `run1-archive` and its log in `~/runs/qwenchip-8-run1.log`.
What changed in the loop since run 1: lead role first at startup with DIRECTION.md and contradiction rulings, checks (CHECKS.md) with regression bisect, REFERENCES.md downloader, `firstdiff`, .gitignore hygiene, web access for the models (docs and data only, no executables), role-coloured logs.

| Date | Who | What | Why |
|---|---|---|---|

## Run 3 (restart from scratch, 2026-12-10)
Starting state: the same as run 2 (commit ee5d6a2: GOAL.md unchanged, .gitignore, roms/ with LICENSES.md). Run 2 is kept as git tag `run2-archive` (branch openloop/2026-12-09-run2) and its log in `~/runs/qwenchip-8-run2.log`. Run 2 reached phase 3 in ~4.5h, then spent ~17h on one M4 quirks bug (lineage 2.12, 66 attempts) and was parked.
What changed in the loop since run 2: ARCHITECTURE.md bootstrap and MVP-first planning (walking skeleton, playable MVP, then conformance); lineage stall detection (every 12 attempts on one plan root: up to 3 local rethink rounds, then a read-only outside consultant, then park); split depth counts dashes; QA ignores bookkeeping slips; finished PLAN.md items archived to PLAN-archive.md; curate every 10 KB of notes; references from any public https host (no executables, no LAN). Outside consultant: Cursor agent, claude-opus-5-5-high, at most 2 calls a day, logged below automatically.

| Date | Who | What | Why |
|---|---|---|---|
| 2026-12-10 | Claude Code (asked by the user) | archived run 2, reset to the run 2 starting state, this section | fresh run to measure the new loop |
