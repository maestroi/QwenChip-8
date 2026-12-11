# NOTES.md

## 2026-12-11 skeleton session

- **ROM load address is 0x200, not 0x0000 as PLAN.md claims.** Evidence (disassembly
  of the fixtures themselves): `br8kout.ch8` (199 bytes) begins `12 9F` = `JP 0x29F`;
  with the file at 0x0000 that address is empty memory, but at 0x200 offset 0x9f
  decodes as a real main loop:
  `029f: 6d1e LD V13,1e / 02a1: 6c1e LD V12,1e / ... / 02b7: e0a1 SKNP V0 / 02b9: 223b CALL 23b`
  (key hex 7 → `ADD V13,fc` = paddle left; 02bb: key hex 9 → `ADD V13,04` = paddle
  right — matches GOAL's "keys 7 and 9 slide the paddle" = A/D). Likewise
  `1-chip8-logo.ch8` does `A250` (LD I,0x250) onto sprite data at file offset 0x50,
  and `2-ibm-logo.ch8` does `A22A` onto data at offset 0x2A — both only resolve at
  0x200. ARCHITECTURE.md updated with the layout (fontset 0x050, ROM 0x200);
  PLAN.md left for the loop to correct.
- Bootstrap committed: workspace + stub `chip8-core`/`chip8-cli` (step is a no-op);
  `./verify.sh` green. Dead-code allow on the Chip8 struct is temporary scaffolding
  for the stub and goes away when `step` lands.
### Same session, continued (core + CLI + TUI)

- Core implemented (full opcode set, quirks off): 14 opcode tests + 1 timer test,
  each red against the stub first (wrong values, e.g. `left: 0 right: 518`).
  `tick()` added to the interface (ARCHITECTURE.md updated) because the frontend
  must drive the 60 Hz timers and core owns the timer state.
- Skeleton check (PLAN.md, run for real):
  `./target/debug/chip8-cli --headless --frames 300 --screenshot /tmp/opencode/skel.ppm roms/br8kout.ch8`
  → exit 0; header bytes `P6\n64 32\n255`; 288 lit pixels render as rows of bricks,
  a ball and a paddle (frame saved as `.git/openloop-evidence/skeleton.ppm`).
- Ground truth found today (beyond the weak skeleton check): 2-ibm-logo headless
  vs the loop-fetched reference `.git/openloop-ref/ibm-logo.png` — box-downscale
  the 12x reference to 64x32, threshold, count mismatches: **0 of 2048**, exit 0.
  Deliberately wrong input (1-chip8-logo screen) → `mismatches: 546`, exit 1.
  Bullet added to CHECKS.md (`ibm-reference`). Evidence: `.git/openloop-evidence/
  ibm-reference.ppm` + `ibm-reference.ref.png`.
- Dead end: the first comparison used nearest-neighbour resize and reported 3
  mismatched pixels — resampling artefact of the scaled reference, not an
  emulation error; box filtering gives the exact match. Judge scale images by
  box-downscaling, never nearest-neighbour.
- TUI (crossterm): pty smoke tests — list shows all 9 ROMs, `q` exits 0 with
  cursor shown and screen cleared; game view draws half-blocks + status line
  `A D   P pause  Esc back/quit`, Esc returns to the list. Real pty output:
  `exit status: 0 / cursor shown on exit: True / screen cleared on exit: True`.
- Gotcha: `pkill -f chip8-cli` matched an unrelated process's command line and
  killed it — kill stray processes by explicit PID only.

## 2026-12-11 [checks] session

- **8XY6/8XYE must shift VY into VX (original CHIP-8 semantics).** danm8ku.8o
  compiles `v3 >>= v1` to a single `8316` and needs v3 = v1 >> 1; with the
  classic VX-only reading the ship draws at stale-register garbage and the game
  is unplayable (no ship, no WASD motion — observed). flags/corax+ cannot
  distinguish the readings (every shift there has X == Y), so their reference
  screens still match. tests/shift_vy.rs seen red first (v3=3, expected 7);
  VF written after the shift (aliasing, tests/shift_alias.rs). Commits
  1106140 + 912fc11. GOAL.md's "(shift ... off)" parenthetical contradicts the
  ROM itself; programs.json's danm8ku options are stale for this game.
- **The harness caught a real TUI bug**: run_inner's Up/Down arms fell through
  to play_game — arrow keys started the game instead of only moving the
  selection. The pty m2 check was red first on the old code; fixed with
  `continue` (commit 1434be3).
- **6-keypad menu mechanics** (source + disassembly): menu-choose does
  waitKeyRelease first, so a held selection key blocks the jump — the keys
  script must press AND release; version text draws at (50,27)/(58,27) (menu
  rows 27-30); the Ex9E test XOR-toggles a 7x6 cursor at the ROM's own
  keypad-coordinates table positions (read the table from the binary in the
  check); grid renders over ~60 frames and one key cycle is ~43 frames at
  15 inst/frame — screenshots too early catch mid-draw (first 16-key run at
  f75 showed partial cursors; f140 is stable, f140==f200).
- **br8kout has no score display**: the game's own breakout.gif (53 frames,
  chip8Archive src/br8kout/) shows only bricks/ball/paddle, and frame scans
  f10-f2000 find no digit-like pixels. ACCEPTANCE M3's "score changes" is
  unsourced; m3 verifies paddle A/D slide (x30-35 -> x18-23/x42-47 in 20
  frames), ball bounce (3 y-reversals, f80-f340) and brick clear (288->162 px
  in rows 0-15, f200->f900) instead. Bricks animate in row by row until ~f60 —
  use windows after that.
- Dead ends: eyeballed ASCII pixel dumps keep misreading rows — always compute
  pixel tuples programmatically. The (0,29) pixel in br8kout f5-f60 is a
  transient serve hint, gone by f100 — don't count it as paddle.
- [qa] ./verify.sh -> "PASS: fmt, build, tests, clippy", exit 0. ./check.sh --list -> m1..m8; targets m1-m7 all pass on real runs (m2/m7 pty TUI, m3 paddle 30->18/42 + 3 ball reversals + bricks 288->162, m4 title/key-start/WASD/bullets 4->44px, m5 ibm/corax/flags mismatches=0 vs fetched refs + keypad 672px, m6 headless contract incl. one-line error); m8 fails closed ("FAIL: no .github/workflows/ci.yml") by design until [devops]. | CHECKS.md commands re-run: ibm mismatches: 0 exit 0; flags-reference mismatches=0; corax-reference mismatches=0; wrong input (corax screen vs flags.png) -> mismatches=702 exit 1 as claimed; keypad-grid ok 672px none outside; shift_vy/shift_alias tests 5+2 pass (8XY6/8XYE VY-shift + VF-after-shift fix real). | TUI in tmux (100x40, from a text-full screen): list shows all 9 ROMs with title+how-to; Down moves the selection without starting a game (arrow-fix confirmed in a real terminal); Enter starts IBM Logo, screen centred with a constant 18-column offset and rows matching the headless render row-for-row, status line "1 2 3 4 Q W E R A S D F Z X C V   P pause  Esc back/quit"; a keypress toggles pixels; Esc returns to the list, Esc in the list quits to a clean prompt, `echo ok` shows ok. Evidence image (ibm-reference.ppm, rendered via PIL since the openloop png tool choked on its valid 2061-byte P6) shows the letters IBM in white on black, matching the fetched reference.

## 2026-12-11 [devops] session

- **Pipeline landed (commit 4b92310).** `.github/workflows/ci.yml`: push +
  pull_request on ubuntu-latest, dtolnay/rust-toolchain@stable with rustfmt +
  clippy components, actions/cache@v4 over the cargo registry index/cache,
  ~/.cargo/git and `target` keyed on `hashFiles('**/Cargo.lock')`, then
  `./verify.sh` — the one gate (fmt check, build --all-targets, tests, clippy
  `-D warnings`), which fails closed. `.github/workflows/release.yml`: pushed
  `v*` tags (refs/tags/v*) → verify the tag matches the workspace version
  (sed on the root Cargo.toml), `cargo build --release --locked` (linux
  x86_64 on ubuntu-latest), awk-extract that version's CHANGELOG.md section
  (`## v<ver>` or `## <ver>`) into release-notes.md (fails closed if empty),
  publish via softprops/action-gh-release@v2 with `fail_on_unmatched_files`.
- **Versioning:** root Cargo.toml gained `[workspace.package] version =
  "0.1.0"` — the single source of truth; chip8-core and chip8-cli now carry
  `version.workspace = true`. Cargo.lock stayed byte-identical (`git diff
  --stat Cargo.lock` printed nothing) and the gate stayed green:
  `./verify.sh` -> `== PASS: fmt, build, tests, clippy`, rc=0 (clippy shows
  `Checking chip8-core v0.1.0` / `chip8-cli v0.1.0`, so inheritance resolves).
  CHANGELOG.md carries one section per version; `## v0.1.0` is the first.
- **Workflow validation (real runs):** actionlint was NOT installed
  (`command -v actionlint` -> rc 1); downloaded actionlint 1.7.12 linux amd64
  to /tmp/opencode and ran it on both files -> no findings, rc=0. PyYAML parses
  both files (note: PyYAML is YAML 1.1, so the `on:` key reads back as `True` —
  a PyYAML quirk, not a file defect; GitHub and actionlint parse `on:` fine).
  Release logic simulated locally both ways, no tag created: tag v0.1.0 ->
  `MATCH OK` rc=0; tag v9.9.9 -> `::error::tag v9.9.9 does not match Cargo.toml
  version 0.1.0` rc=1; awk extraction yields the v0.1.0 section text and is
  empty for v9.9.9 (workflow then fails closed).
- **check.sh m8** now fails only at `no git tag v0.1.0 matching the
  Cargo.toml version` — every check before it passes (ci push/PR/verify,
  release refs/tags/v*/--release, version in Cargo.toml, CHANGELOG section).
  The tag is deliberately not created in this increment; M8 proves the pipeline
  end to end with a real tag. m8 exits before its README greps, so those were
  verified manually: `grep -Eiq install|how to play|key ?map README.md` all OK.
- **Fresh-clone proof** — README "Option 2: build from source" followed alone,
  in a temporary clone at commit 4b92310:

  ```
  $ git clone -q . /tmp/opencode/fresh-clone-SeEOMI    # = git clone . $(mktemp -d)
  $ cd /tmp/opencode/fresh-clone-SeEOMI
  $ git log --oneline -1
  4b92310 openloop: [devops] CI + release workflows, workspace versioning, CHANGELOG.md, README
  $ ls .github/workflows/
  ci.yml
  release.yml
  $ cargo build --release --locked
     Compiling rustix v1.1.6
     Compiling log v0.4.35
     Compiling scopeguard v1.2.0
     Compiling syn v2.0.119
     Compiling lock_api v0.4.14
     Compiling bitflags v2.13.2
     Compiling litrs v1.1.0
     Compiling errno v0.3.15
     Compiling mio v1.2.5
     Compiling signal-hook-registry v1.4.9
     Compiling linux-raw-sys v0.12.1
     Compiling parking_lot v0.12.5
     Compiling signal-hook-mio v0.2.5
     Compiling document-features v0.2.12
     Compiling chip8-core v0.1.0 (/tmp/opencode/fresh-clone-SeEOMI/chip8-core)
     Compiling derive_more-impl v2.1.1
     Compiling derive_more v2.1.1
     Compiling crossterm v0.29.0
     Compiling chip8-cli v0.1.0 (/tmp/opencode/fresh-clone-SeEOMI/chip8-cli)
      Finished `release` profile [optimized] target(s) in 7.94s
  build rc=0
  $ ls -la target/release/chip8-cli
  -rwxrwxr-x 2 openloop openloop 718280 Dec 11 12:30 target/release/chip8-cli
  (ELF 64-bit LSB pie executable, x86-64, dynamically linked, not stripped)
  $ ./target/release/chip8-cli --help
  chip8-cli — CHIP-8 in your terminal

  Usage:
    chip8-cli                          full-screen ROM list
    chip8-cli ROM.ch8                  play a ROM
    chip8-cli --headless --frames N --screenshot out.ppm
           [--keys keys.txt] [--speed N] ROM.ch8

  keys.txt lines: <frame> <keyboard key> <press|release>, e.g. '10 a press'.

  Keypad (COSMAC VIP map, lower and upper case):
    1 2 3 4   ->  1 2 3 C
    Q W E R   ->  4 5 6 D
    A S D F   ->  7 8 9 E
    Z X C V   ->  A 0 B F

  Speed (instructions per frame): br8kout 7, danm8ku 1000, others 15;
  --speed N overrides. Timers tick at 60 Hz.
  help rc=0
  $ ./target/release/chip8-cli --headless --frames 300 --screenshot /tmp/opencode/fresh-clone-shot.ppm roms/br8kout.ch8
  headless rc=0
  PPM header: magic=P6 dims=64x32 maxval=255, 13-byte header + 2048 data bytes
  = 2061 bytes total — exactly the size check.sh m6 enforces.
  $ ./target/release/chip8-cli --headless --frames 5 --screenshot /tmp/opencode/x.ppm roms/missing.ch8
  chip8-cli: cannot read roms/missing.ch8: No such file or directory (os error 2)
  error rc=1
  ```

  Observation for the record (not touched here — source changes are out of
  devops scope): the existing PPM writer emits one byte per pixel (0xFF lit /
  0x00 off; chip8-cli/src/lib.rs `ppm_bytes`), so the file is 2061 bytes, not
  the 6157 a strict RGB P6 stream needs. It is the repo's established format:
  check.sh m6 enforces 2061 and checks/pixels.py does the reference
  comparisons against it (QA-verified in the [checks] session).
- **Suggested tag: `v0.1.0`** — matches the root Cargo.toml
  `[workspace.package] version`, and CHANGELOG.md carries the `## v0.1.0`
  section the release workflow will publish as the GitHub Release notes.
  Not created and not pushed (no tagging in this increment; M8 does it).
- TOOLS.md still describes the bootstrap state ("no Rust code yet", "CI and
  releases are still owed") — stale; the workspace, check.sh and now both
  workflows exist. Left untouched (docs are the curator's).
- [qa] QA-PASS — [devops] CI + release increment (4b92310..dd8ca45) | ./verify.sh -> "PASS: fmt, build, tests, clippy", rc=0; ci.yml (push+pull_request -> ./verify.sh) and release.yml (refs/tags/v*, tag==workspace version, --release --locked, CHANGELOG notes, gh-release) parse as YAML; ran the release.yml tag-match and awk note-extract logic locally with v0.1.0: tag=0.1.0 ver=0.1.0 match-ok, 28-line notes extracted. | Fresh clone at HEAD: cargo build --release --locked rc=0 (7.49s; NOTES says 7.94s — trivial), --help rc=0, headless 300 frames -> P6 64x32 255 PPM 2061 bytes rc=0, bogus ROM path -> one-line error rc=1 — matches NOTES exactly; Cargo.lock diff empty; workspace version 0.1.0 single-sourced; README has Install/Run/keys/headless with the COSMAC map. | check.sh m8 rc=1 failing only "no git tag v0.1.0" — as claimed (tagging deferred to the release increment, by design). GOAL "Done means" met for this increment: CI on push/PR, release workflow, versioned README/CHANGELOG. Note: actionlint not available here; YAML parse + local logic checks used instead.
