# CHECKS.md — ground-truth checks and their current status

One bullet per ground-truth check that passes right now, tagged with the
milestone it proves, so regressions can be found automatically. Exit 0 = pass.

- **skeleton**: `cargo build --workspace && ./target/debug/chip8-cli --frames 30 --screenshot /tmp/opencode/skeleton.ppm roms/1-chip8-logo.ch8 && test "$(stat -c %s /tmp/opencode/skeleton.ppm)" -eq 6157 && sh scripts/evidence.sh` (Phase 0; 2026-12-11; exact P6 size 6157 = 13-byte header + 64*32*3; evidence.sh also rejects a solid-blank frame; seen to fail on a missing ROM: exit 1)
- **tui-pty**: `cargo test -p chip8-cli --test tui_pty` (Phase 0/M6 frontend; 2026-12-11; runs the real binary under a python3 pty: `--tui roms/br8kout.ch8`, sends 'a'/'d'/Esc, asserts exit 0, half-block glyphs rendered, ECHO+ICANON restored. Can fail: seen failing on the pre-fix code (stty via Command::output(), null child stdin -> EXIT=1, GLYPHS=0) and on an intermediate fix where spawn() leaked stdout (saved="" -> restore fails, ECHO=0). Evidence: .git/openloop-evidence/tui-pty.txt)

- **verify-gate** (M1): `./verify.sh` (2026-12-11; exits 0, prints "== PASS: format, build, tests, clippy, evidence ratchet" — fmt, workspace build incl. tests, clippy -D warnings, and the evidence ratchet all pass)
- **m1-help** (M1): `./target/debug/chip8-cli --help | grep -Fxq 'usage: chip8-cli [--frames N] [--screenshot out.ppm] [--input keys.txt] ROM'` (2026-12-11; exact documented usage line, exit 0 = pass; can fail: seen exit 1 against a stub printing a wrong usage line — /tmp/opencode/wrong-cli)
- **evidence-ratchet** (M4, skeleton stage): `sh scripts/evidence.sh` (2026-12-11; "evidence: ok (6157 bytes, 1573 non-zero)", exit 0 — runs the CLI headless on 1-chip8-logo, rejects a wrong-size or solid-blank frame; still the minimal floor, M4 makes it the full ratchet)
- **m4-evidence-gate** (M4, skeleton stage): `sh scripts/checks/m4.sh` (2026-12-11; exit 0 — verify.sh prints the evidence-ratchet PASS line and the raise-only spot check works: evidence.min +1000000 makes evidence.sh fail and is restored; proves the gate mechanism, not a meaningful floor — evidence.min is still 1 until M4 raises it)
- **m7-keypress** (harness/M7 headless leg, GOAL.md #3): `sh scripts/checks/m7.sh` (2026-12-11; title frame non-blank at 10 frames (6157 bytes, >100 non-zero), then 600-frame runs with and without `--input` (danm8ku `100 5 press`/`110 5 release`) must differ — matched frame counts, so the diff is the keypress, not the title animation. danm8ku reacts to keys 5/7/8/9 press+release (ExA1 start chain, Ex9E gameplay); key 1 is inert. Can fail: seen failing with an inert key-1 script via the M7_KEYS_FILE override ("input inert", exit 1); the pre-fix m7 passed on inert input (QA false-green). Evidence: .git/openloop-evidence/m7-nokey.ppm + m7-play.ppm)
- **danm8ku-title** (re-verify/M7 core): `cargo test -p chip8-core --test danm8ku_title` (2026-12-11; runs danm8ku 60 headless frames with game_defaults and compares the title band rows 0x0B-0x14 against masks extracted from the chip8Archive reference title.gif frame 0 — mismatch ratchet <=8 px, plus >=30 px floor. Can fail: seen failing on the pre-fix code ("frame 60 too sparse: 0 px", band mismatch 307). The PLAN probe `--frames 60` now yields 919 non-zero PPM bytes > 100.)

- **m2-logo** (M2): `sh scripts/checks/m2.sh` (2026-12-11; renders
  `roms/1-chip8-logo.ch8` + `roms/2-ibm-logo.ch8` 30 headless frames, both
  pixel-exact — 0 mismatch px, ratchet M2_MAXDIFF=0 — against the upstream
  suite's own reference PNGs stored in `scripts/checks/refs/` (amber-toned
  768x384; compare = luminance-binarised, NEAREST 12x downscale, per the
  suite README's documented logo screens). Can fail: seen exit 1 "mismatch
  2048 px" with the pre-fix RGB-exact/bicubic comparison, and exit 1 when the
  reference is deliberately swapped for a solid-white PNG
  (tests/test_m2_refs.py, both directions), and exit 1 "mismatch 1 px" when
  the real reference is perturbed by a single 12x12 block
  (tests/test_m2_strength.py — proves the ratchet catches single-pixel-scale
  defects proportionally, audited 2026-12-11: ref luminance 106/196 straddle
  the 127 threshold, refs byte-identical to upstream, inverted frame -> 2048).
  Evidence:
  .git/openloop-evidence/m2-chip-8-logo.ppm + m2-ibm-logo.ppm)

**Failing / inconclusive ground truth (2026-12-11, run once each):**

- `./target/debug/chip8-cli --frames 60 --screenshot f.ppm roms/danm8ku.ch8`
  → RESOLVED 2026-12-11 (was BLANK, 13 non-zero bytes): root cause was the
  load/store-increment quirk default, not a missing opcode; see the
  danm8ku-title bullet above (919 non-zero bytes at 60 frames now).
- `roms/7-beep.ch8` frame blank at 60 frames — INCONCLUSIVE, not a verdict:
  the suite README says the speaker icon flashes in SOS morse pattern, so a
  gap frame is expected sometimes; the M3 reference picture decides. But the
  CLI prints nothing about the beep flag (grep: no 'beep' in chip8-cli/src),
  so M3's "observable in headless output" is not yet implemented.
- All 8 non-quirks ROMs run headless exit 0 with a 6157-byte PPM; nonzero
  bytes: logo 1573, ibm 703, corax+ 1702, flags 838, keypad 985, beep 13,
  br8kout 916, danm8ku 919 (after the quirk fix; was 13). Br8kout is alive
(frames differ at 30 vs 60) and renders byte-identical frames under both
load/store-increment settings.
- Reference compares run but fail on missing fixtures (harness exists; each
  run once 2026-12-11): `sh scripts/checks/m2.sh` → RESOLVED 2026-12-11
  (refs stored under `scripts/checks/refs/`, both logos pixel-exact, see
  m2-logo bullet); `m3.sh` exit 1 — the corax+/flags references are not
  stored yet (download from REFERENCES.md); `m5.sh` exits 1 — `keys.txt` missing;
  `m8.sh` exits 1 — version lines missing (`grep -c '^version'` = 0 root /
  1 core / 1 cli, the check needs 3). Passing today: `m1.sh`, `m2.sh`,
  evidence.sh, `m7.sh`; tui_pty and danm8ku_title run inside `./verify.sh`.

Weak-check note: the skeleton/evidence checks prove "not blank + exact size",
which proves little about correctness — pixel-match ratchets against the
upstream references named in REFERENCES.md replace them (M2/M3; never a
golden recorded from our own output while the screen is wrong). Also weak
right now (2026-12-11): `evidence.min` is 1, so the evidence-ratchet bullet's
"ok" only proves the frame is not fully blank — M4 must raise it to a
meaningful floor (logo frame = 1573 non-zero bytes on 2026-12-11); and
`m7.sh` proves input changes the frame, not that play starts (craft moves /
fires) — the M7 item says so explicitly. Also weak: the [ux] report items are
covered only by file-existence checks (`test -s reports/*.md`) — the report's
content is unverified until a QA pass reads it; and `m6.sh` currently delegates
to `m5.sh`, so it does not yet prove M6's alive leg (noted in the M6 item).
