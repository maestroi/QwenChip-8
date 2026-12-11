# CHECKS.md — ground-truth checks and their current status

One bullet per ground-truth check that passes right now, tagged with the
milestone it proves, so regressions can be found automatically. Exit 0 = pass.

- **skeleton**: `cargo build --workspace && ./target/debug/chip8-cli --frames 30 --screenshot /tmp/opencode/skeleton.ppm roms/1-chip8-logo.ch8 && test "$(stat -c %s /tmp/opencode/skeleton.ppm)" -eq 6157 && sh scripts/evidence.sh` (Phase 0; 2026-12-11; exact P6 size 6157 = 13-byte header + 64*32*3; evidence.sh also rejects a solid-blank frame; seen to fail on a missing ROM: exit 1)
- **tui-pty**: `cargo test -p chip8-cli --test tui_pty` (Phase 0/M6 frontend; 2026-12-11; runs the real binary under a python3 pty: `--tui roms/br8kout.ch8`, sends 'a'/'d'/Esc, asserts exit 0, half-block glyphs rendered, ECHO+ICANON restored. Can fail: seen failing on the pre-fix code (stty via Command::output(), null child stdin -> EXIT=1, GLYPHS=0) and on an intermediate fix where spawn() leaked stdout (saved="" -> restore fails, ECHO=0). Evidence: .git/openloop-evidence/tui-pty.txt)

- **verify-gate** (M1): `./verify.sh` (2026-12-11; exits 0, prints "== PASS: format, build, tests, clippy, evidence ratchet" — fmt, workspace build incl. tests, clippy -D warnings, and the evidence ratchet all pass)
- **evidence-ratchet** (M4, skeleton stage): `sh scripts/evidence.sh` (2026-12-11; "evidence: ok (6157 bytes, 1573 non-zero)", exit 0 — runs the CLI headless on 1-chip8-logo, rejects a wrong-size or solid-blank frame; still the minimal floor, M4 makes it the full ratchet)

**Failing / inconclusive ground truth (2026-12-11, run once each):**

- `./target/debug/chip8-cli --frames 60 --screenshot f.ppm roms/danm8ku.ch8`
  → exit 0 but the frame is BLANK (13 non-zero bytes = PPM header only; same
  at 20 frames). The danm8ku title must show. PLAN.md re-verify item attacks
  this root cause.
- `roms/7-beep.ch8` frame blank at 60 frames — INCONCLUSIVE, not a verdict:
  the suite README says the speaker icon flashes in SOS morse pattern, so a
  gap frame is expected sometimes; the M3 reference picture decides. But the
  CLI prints nothing about the beep flag (grep: no 'beep' in chip8-cli/src),
  so M3's "observable in headless output" is not yet implemented.
- All 8 non-quirks ROMs run headless exit 0 with a 6157-byte PPM; nonzero
  bytes: logo 1573, ibm 703, corax+ 1702, flags 838, keypad 985, beep 13,
  br8kout 916, danm8ku 13. Br8kout is alive (frames differ at 30 vs 60).
- Reference compares (M2/M3/M5/M7) cannot run: `scripts/checks.sh`/`m*.sh`
  and the reference pictures under `scripts/checks/refs/` do not exist yet
  (Phase 0.5 harness item; refs are in REFERENCES.md, not stored locally).

Weak-check note: the skeleton/evidence checks prove "not blank + exact size",
which proves little about correctness — when `scripts/checks/` lands,
"non-blank / exit 0 / file exists / count" assertions must be replaced by
pixel-match ratchets against the upstream references named in REFERENCES.md
(never a golden recorded from our own output while the screen is wrong).
