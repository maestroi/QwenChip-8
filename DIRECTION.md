# DIRECTION.md — lead's note (read first every session)

**Focus:** the `[skeleton]` increment (top of PLAN.md): bootstrap the workspace (root
`Cargo.toml`, `chip8-core`, `chip8-cli`) so the real ROM runs end to end — prove with
`chip8-cli --headless --frames 300 --screenshot /tmp/opencode/skel.ppm roms/br8kout.ch8`
(exits 0, PPM header `P6 64 32`), then close `[M1]` with `./verify.sh` printing PASS.

**Parked:** M4–M8, quirks/exact conformance and polish — none can run until the binary
exists; start nothing (incl. check.sh's ROM targets) before the skeleton check and
`./verify.sh` are green.

**Watch:** fresh bootstrap, no repeated-failure pattern yet; the only red check is the
expected "no Cargo.toml" failure. Standing risk: stacking green unit tests while no
end-to-end check has run (LESSONS.md) — wire the skeleton first, exactness later.

**Rulings:**
- `./verify.sh` failing with "no Cargo.toml" is the expected fresh-bootstrap failure (ACCEPTANCE.md M1), not a tooling failure; no fix item added — unchecked `[skeleton]` and `[M1]` already cover it (skip rule: equivalent unchecked line exists).
- No separate wiring increment inserted at the top of PLAN.md: the existing top item `[skeleton]` IS the wiring increment — it names the exact files (root Cargo.toml, chip8-core, chip8-cli with headless runner + PPM writer) and the command that must run (`chip8-cli --headless --frames 300 --screenshot /tmp/opencode/skel.ppm roms/br8kout.ch8`); adding another would duplicate it.
- No ROM/reference-compare check can run today (no `chip8-cli` binary, no `check.sh`), so none was run and no per-ROM fix items were added; the only ground-truth check run this session was `./verify.sh`.
- CHECKS.md created with zero passing bullets (no check passes today); future bullets get tagged with the milestone they prove.
- The skeleton check (exit 0 + `P6 64 32` header) is weak by design (file-exists class); behavioural proof lives in M3/M5 — noted in CHECKS.md, no strengthening increment added now since M3/M5 already carry it.
- PLAN.md left unedited this session: no failing check without an equivalent unchecked item, no `- [x]`/`- [!]` items exist, no goldens recorded, no evidence files to rename, dependency order already holds.
