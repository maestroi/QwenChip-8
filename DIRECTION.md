# DIRECTION.md — read first, every session

**Focus:** Bootstrap the workspace and wire the thinnest end to end path: root Cargo.toml +
chip8-core + chip8-cli so a real ROM runs headless — `sh scripts/check.sh skeleton` passes,
i.e. `target/debug/chip8-cli --frames 600 --screenshot out.ppm roms/1-chip8-logo.ch8` exits 0
and writes a 64x32 PPM whose logo pixel-matches the suite reference picture (not merely
non-blank). Then `./verify.sh` green (M1).

**Parked:** CI/devops (moved below M1–M3 — its check runs ./verify.sh, which cannot pass
before the workspace exists); M4–M6, tester runs, polish (no product to test yet); exact
conformance and quirks auditing come after the MVP (real programs run and are seen).

**Watch:** Two bootstrap sessions died on model failures — no code regressions exist yet.
`target/` holds stale artifacts from those dead runs with no source behind them: never trust
or commit them. Once code lands, watch LESSONS.md's pattern: green unit tests with a red
end-to-end check means unwired parts — attack the wiring, not more units.

**Rulings:** (no earlier DIRECTION.md existed; all rulings are from this lead run, 2026-12-11)
- No code exists (`git ls-files`: docs + roms only); every milestone M1–M6 is unstarted; there are no `- [x]` claims to re-verify.
- `verify.sh` failing closed with "no Cargo.toml" is the true current state, not a tooling failure; M1 is the first gate.
- The `[devops]` CI item was moved below M1–M3 because its fresh-clone `./verify.sh` check cannot pass before the workspace exists.
- M2's "pixels not all one value" criterion is weak per GOAL; strengthened in PLAN.md to a pixel-match ratchet against the suite's `pictures/chip-8-logo.png`.
- M4 goldens: a golden hash may only be recorded after the screen is verified against the suite's reference picture and shows no failure mark; until then a ratchet on pixel-match against the reference.
- roms/ is tracked despite GOAL.md's "git-ignored": the committed fixtures stay the source of truth (TOOLS.md); never add new binary ROMs without a LICENSES.md entry.
- Evidence naming: GOAL.md's `frame.ppm`/`evidence.txt` for evidence.sh outranks LESSONS.md's `<check>.png` naming; check.sh evidence follows `<check>.png/.ref.png/.txt`.
- Cowgod's reference is http-only (https transport fails here); cited as http in REFERENCES.md, with Tobias Langhoff's guide as the https opcode reference.
- `target/` stale artifacts from aborted runs: ignore them, add `target/` to `.gitignore` in the devops increment, never commit them.
