# DIRECTION.md — qwenchip-8

**Focus:** Build the Phase 0 skeleton — the thinnest end-to-end path: root
`Cargo.toml` (chip8-core + chip8-cli), `chip8-core/src/cpu.rs` (00E0, DXYN,
plus the minimal ops to boot a ROM) and `quirks.rs`, `chip8-cli/src/main.rs`
(`--frames/--screenshot/--input/--tui`), `render.rs`, `input.rs`, `tui.rs`, and
`scripts/evidence.sh`. Proof: `cargo build --workspace &&
./target/debug/chip8-cli --frames 30 --screenshot /tmp/opencode/skeleton.ppm
roms/1-chip8-logo.ch8 && test -s /tmp/opencode/skeleton.ppm && sh
scripts/evidence.sh` exits 0 with real output pasted into NOTES.md.

**Parked:** Danm8ku (M7), M8 polish, the CI pipeline item (moved to Phase 5 —
devops, not in GOAL/ACCEPTANCE, must not queue ahead of the MVP), and any
chasing of `5-quirks.ch8` (explicit non-goal). Nothing reference-comparison
(M2/M3) until the skeleton binary exists.

**Watch:** No failure pattern yet — first build session. The bootstrap left
stale `target/debug/*.rlib` with no source (ignored build output, harmless);
verify.sh fails closed as designed, so "nothing passes" is the honest baseline.

**Rulings:**
- MVP is M6 (Br8kout played in the TUI, proven headless); M1–M5 are the
  correctness/evidence work beneath it; M7, M8 and CI come after the MVP.
- The CI pipeline item moved from Phase 0.5 to Phase 5: it serves no GOAL.md
  acceptance item and would otherwise queue ahead of MVP work.
- `5-quirks.ch8` is excluded (GOAL non-goal): choose quirks defaults that make
  the games in `roms/` play, document them, do not chase the quirks ROM.
- M2/M3 references are the upstream suite's own documented screens
  (`pictures/*.png` + README, URLs verified, stored under `scripts/checks/refs/`);
  never record a golden from our own output until it matches those references —
  ratchet the mismatch first, lower it as fixes land.
- Evidence naming follows GOAL.md (`frame.ppm` + `evidence.txt` in
  `.git/openloop-evidence/`); GOAL outranks LESSONS' per-check naming — per-check
  naming applies when a check produces multiple artifacts.
- CHECKS.md starts with zero passing bullets: on the bootstrap branch no
  ground-truth check passes (verify.sh fails closed: no Cargo.toml).
- Stale `target/debug/*.rlib` files from the pre-bootstrap experiment are
  ignored build output; never commit them, keep `/target/` ignored.
