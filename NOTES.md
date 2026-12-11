# NOTES.md

## 2026-12-11 — Phase 0 skeleton (first unchecked PLAN item)

Done: root Cargo.toml (chip8-core + chip8-cli, resolver 2, edition 2021, zero
deps), chip8-core (cpu.rs full opcode set, quirks.rs with documented
defaults), chip8-cli (lib+bin: main.rs args, render.rs PPM/half-block,
input.rs keys.txt + run_headless, tui.rs raw-mode via stty), scripts/evidence.sh
+ evidence.min, `/target/` gitignored, Cargo.lock committed.

TDD: tests written first (chip8-core/tests/skeleton.rs, chip8-cli/tests/
skeleton.rs) against compiling stubs; all 12 failed on values (red), then the
real code made them pass. Two test-data bugs of my own caught by the red run:
`20 06` is opcode 0x2006 (target 0x006), not 0x206; and the half-block
full-block pixels sat in char row 1, not row 0.

ARCHITECTURE.md updated in this increment (boundary note): Cpu gained
read-only getters regs/i/pc/delay_timer/sound_timer and KeyScript::events(),
because the interface as specified had no way for tests to observe register/
timer state; chip8-cli is lib+bin so integration tests can import its modules;
Quirks fields made pub. quirks.rs documents the chosen defaults (VIP shift,
modern load/store, VIP BNNN, vF reset on, clip) with sources from the suite
README / write-a-chip-8-emulator guide in .git/openloop-ref/. 5-quirks.ch8 not
chased (non-goal); M3 validates the defaults against corax+/flags.

keys.txt format fixed: `<frame> <hex key 0-F> <press|release>`, '#' comments
and blank lines ignored. TUI key map: hex-keypad passthrough plus a->0xA,
d->0xD (Br8kout/Danm8ku paddle keys); Esc exits, terminal restored via
`stty -g` save/restore. TUI not exercisable headless here (no tty) — compiles,
stty path untested until the M6 ux run.

Evidence (real output, skeleton check command exactly as PLAN writes it):

```
$ cargo build --workspace && ./target/debug/chip8-cli --frames 30 --screenshot /tmp/opencode/skeleton.ppm roms/1-chip8-logo.ch8 && test -s /tmp/opencode/skeleton.ppm && sh scripts/evidence.sh
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
wrote /tmp/opencode/skeleton.ppm (30 frames)
evidence: ok (6157 bytes, 1573 non-zero)
check exit: 0
```

Check can fail (deliberately wrong input, missing ROM):

```
$ ./target/debug/chip8-cli --frames 30 --screenshot /tmp/opencode/skeleton-bad.ppm roms/does-not-exist.ch8
chip8-cli: cannot read roms/does-not-exist.ch8: No such file or directory (os error 2)
wrong-input exit: 1
```

verify.sh green end of increment:

```
$ ./verify.sh
...
== Evidence ratchet (scripts/evidence.sh)
evidence: ok (6157 bytes, 1573 non-zero)
== PASS: format, build, tests, clippy, evidence ratchet
verify exit: 0
```

TUI without a tty fails gracefully, no panic:

```
$ ./target/debug/chip8-cli --tui roms/1-chip8-logo.ch8 </dev/null
chip8-cli: tui: stty failed (is stdin a terminal?)
tui-no-tty exit: 1
```

Not done / next: the 1573 non-zero bytes prove "not blank", not "correct logo"
— M2 must pixel-match against scripts/checks/refs/chip-8-logo.png (ratchet,
not golden). Phase 0.5 checks harness (scripts/checks.sh + m1..m8) is next.- [qa] reopened "Skeleton: every module in ARCHITECTURE.md exists and the thinnest": QA failed: Claimed (NOTES/commits): skeleton delivered, incl. "chip8-cli headless/TUI/evidence"; TUI "fails gracefully" only without a tty. Real: ./verify.sh -> "PASS: format, build, tests, clippy, evidence ratchet" (exit 0), evidence "ok (6157 bytes, 1573 non-zero)", logo frame shows "Timendus' CHIP-8 suite" — headless/--help/--input/error paths all true. | But --tui is broken on ANY terminal: python3 pty.fork running `./target/debug/chip8-cli --tui roms/1-chip8-logo.ch8` with a real tty prints "chip8-cli: tui: stty failed (is stdin a terminal?)" and exits 1. Cause: tui.rs stty() uses Command::output(), which on rustc 1.100.1 does not inherit stdin (proven: child via output() is notty, via spawn is tty), so stty -g always fails. | Still wrong: the user-facing --tui feature (GOAL.md #1, M6) cannot run at all and no check exercises it. Proof command: run `chip8-cli --tui roms/br8kout.ch8` in a pty, send 'a'/'d'/Esc, capture the half-block frame; fix stty() to pass stdin through (spawn + wait_with_output instead of output()).

QA fix (2026-12-11): TUI now runs on ANY terminal. Two bugs in tui.rs stty():
(1) Command::output() gave the stty child a null stdin (QA's finding) -> fixed
with spawn + Stdio::inherit() + wait_with_output; (2) dead end found while
testing: bare spawn() INHERITS stdout, so wait_with_output captured nothing,
saved="" and the restore `stty ""` failed leaving the terminal in raw mode
(repro: /tmp/opencode/stty_repro.rs printed `stty [""] -> rc=Some(1)`); fixed
by also setting .stdout(Stdio::piped()). TDD: chip8-cli/tests/tui_pty.rs (pty
via python3, keys a/d/Esc) seen failing on old code (EXIT=1, GLYPHS=0) and on
the intermediate fix (ECHO=0), passing after. Proof, real pty run:

```
$ cargo test -p chip8-cli --test tui_pty
test tui_runs_under_a_real_pty ... ok
test result: ok. 1 passed; 0 failed
$ ./verify.sh   (tail)
== PASS: format, build, tests, clippy, evidence ratchet
pty run `chip8-cli --tui roms/br8kout.ch8` + 'a'/'d'/Esc:
exit: 0; bytes: 100424 half-block-glyph-bytes: 41121 redraws: 70
ECHO restored: True ICANON restored: True; frame shows Br8kout brick wall
(full report: .git/openloop-evidence/tui-pty.txt; CHECKS.md bullet: tui-pty)
```
- [qa] QA pass (skeleton + TUI-on-real-terminal fix): ./verify.sh -> "== PASS: format, build, tests, clippy, evidence ratchet", exit 0; sh scripts/evidence.sh -> "evidence: ok (6157 bytes, 1573 non-zero)", exit 0. | Headless/--help/error paths real: --frames 30 --screenshot writes 6157-byte PPM exit 0; --help prints usage exit 0; missing ROM -> "cannot read roms/does-not-exist.ch8" exit 1; --tui </dev/null -> graceful "stty failed" exit 1, no panic. | TUI fix real: cargo test -p chip8-cli --test tui_pty -> 1 passed; my own python3 pty run of `chip8-cli --tui roms/br8kout.ch8` with 'a','d',Esc -> exit 0, ECHO+ICANON restored, 34184 U+2580 glyphs; final frame rendered to /tmp/qa-frame.png shows the Br8kout brick wall (not blank/garbage). | Modules match ARCHITECTURE.md (chip8-core: cpu/quirks; chip8-cli: lib/main/render/tui/input); no unsafe outside comments. | Note (not a rejection): 60-frame PPMs with --input keys.txt vs without are byte-identical; the paddle-moved proof is M5, which NOTES explicitly lists as not done. My pty byte counts (213509) differ from NOTES' (100424) — timing-dependent, same behaviour.
- [re-verify] danm8ku blank frame: root cause was NOT a missing opcode but the
  load/store-increment quirk default. danm8ku's startup grid (0x02CA) draws
  mem[I] per iteration and advances I only via Fx55 LOAD under VIP behavior;
  with the modern default I stayed at 0x203 (byte 0x00) and the loop drew
  nothing for ~600 steps, so the 60-frame window ended inside it (measured:
  first px step 604, 30px step 738 = frame 82 at 600 ips). Ground truth:
  masks for rows 0x0B-0x14 extracted from the chip8Archive reference
  title.gif frame 0 (downloaded as data, never committed); our frame-60 band
  matches 9/10 rows pixel-exact (row 0x14 = 5 px needs ~8 steps more than the
  window gives) -> test ratchet mismatch <= 8. Fix: Quirks::game_defaults()
  load_store_inc = true; all 8 other ROMs render byte-identical frames under
  both settings (measured), br8kout unaffected (diff30-60=122 both ways).
  TDD: chip8-core/tests/danm8ku_title.rs seen red on old code ("frame 60 too
  sparse: 0 px"). Dead end: instruction-rate theory (archive programs.json
  gives danm8ku tickrate 1000 vs br8kout 7); at 600-700 ips a rate-only fix
  still misses frame 60, and the quirk fix alone passes it, so the GOAL rate
  stays 600. Real output: PLAN check nonzero=919 > 100; cargo test -p
  chip8-core --test danm8ku_title -> 1 passed; ./verify.sh -> "== PASS:
  format, build, tests, clippy, evidence ratchet" (exit 0).
- [qa] QA-PASS (increment 3b3fbc3+e69e34f: danm8ku blank-frame fix via VIP load/store-inc default) | ./verify.sh -> "== PASS: format, build, tests, clippy, evidence ratchet", exit 0; evidence "ok (6157 bytes, 1573 non-zero)". | cargo test -p chip8-core --test danm8ku_title -> "1 passed"; chip8-cli --frames 60 --screenshot /tmp/opencode/danm8ku.ppm roms/danm8ku.ch8 -> exit 0, 919 nonzero bytes (claim's counting includes header; pixel region 906 — bookkeeping slip only); rendered image shows a clean "DANM8KU" title, not blank/garbage. | Independent /tmp scratch crate compared framebuffers with load_store_inc false vs true over 3600 steps for all 10 ROMs: all 9 non-danm8ku ROMs differing_rows=0, danm8ku=10 — the "byte-identical either way" claim is true and the fix changes observed behaviour only where needed. | Real pty run of chip8-cli --tui roms/danm8ku.ch8 + Esc -> exit 0, 25586 half-block glyphs, terminal restored: GOAL.md #2 title-in-TUI leg holds; full M7 playability (craft/shooting) remains future work, as NOTES states.
- [harness] Checks harness landed (Phase 0.5): `sh scripts/checks.sh --list` -> exit 0, lists M1-M8; all `scripts/checks/m1..m8.sh` exist, executable, `sh -n` clean. TDD: tests/test_checks_harness.py seen RED on the pre-harness tree (3 failures: "cannot open scripts/checks.sh", "missing .../m1.sh"), 5/5 green after. Honest per-milestone status measured by running each script once: m1 exit 0 (PASS), m2/m3 exit 1 (refs under scripts/checks/refs/ not stored — next step per DIRECTION), m4 exit 0 (verify PASS line + raise-only spot check: evidence.min +1000000 makes evidence.sh fail, restored via trap), m5/m6 exit 1 (keys.txt missing — M5 work), m7 exit 0 (title non-blank + keypress frame differs — headless proxy passes today), m8 exit 1 (PLAN's `grep -c '^version' ... | grep -q 3` fails; also: raw `grep -rn unsafe` matches two doc comments saying "no unsafe", so m8.sh filters comment lines per ACCEPTANCE "outside comments" — detector validated to catch a real `unsafe {}` in a /tmp scratch file). ./verify.sh -> "== PASS: format, build, tests, clippy, evidence ratchet", exit 0. Dead end avoided: root tests/ is safe because the root Cargo.toml is a virtual [workspace] (cargo ignores it).
- [qa] reopened "Checks harness: `scripts/checks.sh` plus `scripts/checks/m1.sh` …": Claimed (NOTES [harness], m7.sh): "m7 exit 0 (title non-blank + keypress frame differs — headless proxy passes today)", i.e. the harness grades M7's headless proof (GOAL.md #3: frame after scripted input differs from before) as PASS. | Real: m7 compares a 10-frame title against a 40-frame with-input run; at matched frame counts the scripted key is inert — `./target/debug/chip8-cli --frames 40 --screenshot X.ppm roms/danm8ku.ch8` with vs without `--input` is byte-identical (cmp), and on roms/6-keypad.ch8 (the key-display ROM) holding all 16 keys from frame 5 (`--frames 60 --input` all-keys file) is byte-identical to plain; the frame m7 sees differ is the title animation, not the keypress, so m7's PASS is a false green masking the broken --input feature (m3/m5/m6 exit on missing refs/keys.txt before their input branches). The CPU key code exists (cpu.rs Ex9E/ExA1/Fx0A/set_key) but no ROM reacts. | Still wrong: m7 must compare input vs no-input at matched frame counts on a ROM that reacts to keys, and --input must actually change observed behaviour. Rest of harness verified real: `sh scripts/checks.sh --list` exit 0 lists M1-M8, m1/m4 exit 0 (m4 raise-only makes evidence.sh fail and restores evidence.min via trap, git clean), m2/m3/m5/m6/m8 exit 1 for honest reasons, m8 unsafe filter catches a real unsafe{} in /tmp, contract test 5/5 OK, `./verify.sh` "== PASS: format, build, tests, clippy, evidence ratchet" exit 0.
- [qa-fix] QA m7 false-green addressed: `--input` was never broken — QA's probes were flawed. Real behaviour (scratch crate on chip8-core public API, tick(16) frame semantics): danm8ku at 600 frames with `100 5 press`/`110 5 release` vs no-input differs in 32 rows (title -> post-start screen); 6-keypad press@0+release@600 key 1 vs none: 25 rows differ; HOLD key 1: 0 rows differ — 6-keypad's menu waits for release (ExA1 helper at 0x202 spins while a key is held), and danm8ku ignores key 1 entirely (its ExA1 start chain at 0x2E4 and Ex9E gameplay at 0x4A4 read keys 5/7/8/9 only). QA's "hold all 16 keys" and key-1 scripts therefore saw no change; matched-count press+release on a reacting key does. m7.sh now compares 600-frame no-input vs `--input` runs (reacting key, matched counts) and honours M7_KEYS_FILE so tests/test_m7_input.py can prove failure: real output — `sh scripts/checks/m7.sh` -> "m7: input changes the frame at matched frame counts (600)" / "m7: PASS", exit 0; `M7_KEYS_FILE=<key-1 script> sh scripts/checks/m7.sh` -> "m7: 600-frame run with scripted input identical to no-input — input inert", exit 1; `python3 -m unittest tests.test_m7_input` RED on pre-fix tree ("AssertionError: 0 == 0 : m7 graded inert scripted input as PASS"), 2/2 OK after; `python3 -m unittest tests.test_checks_harness` 5/5 OK; `./verify.sh` -> "== PASS: format, build, tests, clippy, evidence ratchet" exit 0. Dead ends: tracing with cpu.step() (no timer decrement) made danm8ku look stuck in the delay-timer wait at 0x48C — frame semantics need tick(16); 0x4 is SNE not SE (my misread); "8F17 ignored" was my scan-classifier bug (alu handles 8xy0-7,E). Scope note: post-start danm8ku screen is a sparse bullet pattern (82 px at 2000 frames); full M7 playability (craft moves/fires, GOAL #2) stays parked per DIRECTION — m7 proves GOAL #3's headless leg only.
- [qa] QA-PASS (checks harness + m7 false-green fix) | ./verify.sh -> "== PASS: format, build, tests, clippy, evidence ratchet" exit 0; evidence "ok (6157 bytes, 1573 non-zero)". | sh scripts/checks.sh --list -> exit 0, lists M1-M8; all m1..m8.sh exist, executable, sh -n clean; real exit codes match claims: m1/m4 exit 0 (m4 raise-only spot check works, evidence.min restored, git status clean), m2/m3 exit 1 (refs missing), m5/m6 exit 1 (keys.txt missing), m8 exit 1 (version lines missing). | m7 fix real: sh scripts/checks/m7.sh -> "m7: input changes the frame at matched frame counts (600) / PASS" exit 0; M7_KEYS_FILE=[redacted] key-1 script> -> "input inert" exit 1; .git/openloop-evidence/m7-nokey.ppm vs m7-play.ppm differ (cmp); title PNG shows the DANM8KU text band, play frame shows post-start sparse sprites (matches NOTES' sparse-bullet description). python3 -m unittest tests.test_checks_harness 5/5 OK, tests.test_m7_input 2/2 OK. | Minor bookkeeping (not a rejection): m6.sh delegates to m5 so its failure line is prefixed "m5:"; m2/m3/m5/m6/m8 honestly report their milestones as unmet.
- [m1] M1 closed (no code change — already green, per DIRECTION "Close M1 for free"):
  `./verify.sh` -> "== PASS: format, build, tests, clippy, evidence ratchet" (exit 0);
  `./target/debug/chip8-cli --help` -> usage line + flag docs (exit 0); `sh scripts/checks/m1.sh` -> "m1: PASS" (exit 0).
  Added CHECKS.md bullet m1-help (exact usage line via grep -Fxq); seen to fail (exit 1) on a stub printing a wrong usage line. MILESTONE-MET rewritten for M1 (old m7 content preserved in git history). Next per DIRECTION: M2 — store logo reference PNGs under scripts/checks/refs/ and ratchet m2.sh.
- [qa] QA-PASS (M1 close, commit 13ec067): all claims true, no bookkeeping slips found. | 1. `cargo build --workspace` -> "Finished dev profile", exit 0 (CLI exists, compiles). | 2. `./verify.sh` -> "== PASS: format, build, tests, clippy, evidence ratchet", exit 0; `sh scripts/evidence.sh` -> "evidence: ok (6157 bytes, 1573 non-zero)", exit 0. | 3. `./target/debug/chip8-cli --help` -> exact usage line + 4 flag docs, exit 0; CHECKS.md m1-help `grep -Fxq` exit 0, and a /tmp stub printing a wrong usage line gives exit 1 (bullet's fail-mode claim real). `sh scripts/checks/m1.sh` -> "m1: PASS", exit 0 (ACCEPTANCE M1 met by real output). | 4. User-level: `chip8-cli --frames 30 --screenshot /tmp/qa-m1/logo.ppm roms/1-chip8-logo.ch8` -> exit 0, 6157-byte PPM; PNG view shows "Timendus' CHIP-8 TEST SUITE" logo text (correct, not blank/garbage). pty run `chip8-cli --tui roms/br8kout.ch8` + Esc -> exit 0, 874 half-block glyphs / 17 redraws drawing the brick wall, ECHO+ICANON restored.
- [m2] M2 closed: refs downloaded (curl, data only) from REFERENCES.md into scripts/checks/refs/{chip-8-logo,ibm-logo}.png (768x384 RGBA amber: dark amber = off, bright = on); m2.sh compare fixed RGB-exact+bicubic -> luminance-binarised + NEAREST downscale (measured: old compare 2048 px mismatch on logo = polarity/blur artifacts; new compare 0 px both logos — emulator was already pixel-exact vs the suite README screens). TDD: tests/test_m2_refs.py RED on pre-fix m2.sh ("mismatch 2048 px", exit 1), 2/2 OK after, incl. deliberate fail-mode (solid-white reference swapped in -> m2 exit 1, restored). Real output: `sh scripts/checks/m2.sh` -> "m2: 1-chip8-logo frame matches scripts/checks/refs/chip-8-logo.png (0 mismatch px <= 0) / m2: 2-ibm-logo frame matches scripts/checks/refs/ibm-logo.png (0 mismatch px <= 0) / m2: PASS" exit 0; `./verify.sh` -> "== PASS: format, build, tests, clippy, evidence ratchet" exit 0. CHECKS.md m2-logo bullet added. Next: M3 (corax+/flags refs, same pattern).
- [qa] QA-PASS (M2 close, df80a2c): all claims true. | ./verify.sh -> "== PASS: format, build, tests, clippy, evidence ratchet" exit 0; sh scripts/evidence.sh -> "evidence: ok (6157 bytes, 1573 non-zero)". | sh scripts/checks/m2.sh -> both logos "0 mismatch px <= 0 / m2: PASS" exit 0; refs byte-identical to upstream (curl + cmp of both REFERENCES.md URLs); python3 tests/test_m2_refs.py -> 2 tests OK (real fail-mode: white ref -> m2 exit 1, ref restored, git status clean after). | User-level: `chip8-cli --frames 30 --screenshot /tmp/qa-m2/{logo,ibm}.ppm roms/{1-chip8-logo,2-ibm-logo}.ch8` exit 0, PNG views show the "Timendus' CHIP-8 TEST SUITE" logo and striped IBM letters (matches ACCEPTANCE M2); --help exit 0; pty run `--tui roms/1-chip8-logo.ch8` + Esc -> exit 0, 9105 half-block glyphs, ECHO+ICANON restored.
- [fix-audit] M2 fix-item audit (first unchecked PLAN item, dispatched by loop; DIRECTION parks it — condition not met, audit confirms): the check is NOT weak, nothing to repair. Real measurements: (1) ratchet at 0 — `sh scripts/checks/m2.sh` -> "0 mismatch px <= 0 / m2: PASS" exit 0, cannot ratchet lower; (2) refs faithful — `curl` of both REFERENCES.md URLs + `cmp` -> "chip-8-logo: byte-identical to upstream", "ibm-logo: byte-identical to upstream"; (3) threshold sound — PIL audit: each ref has exactly two luminance values [106, 196] (amber off (153,102,0) / on (255,204,0)), 127 straddles them, 0 non-uniform 12x12 blocks (NEAREST downscale exact); (4) discriminative — adversarial compares: inverted frame -> 2048 mismatch, frame shifted 1px -> 456, real ref perturbed by one 12x12 block -> `m2: 1-chip8-logo frame mismatch 1 px vs scripts/checks/refs/chip-8-logo.png > M2_MAXDIFF 0` exit 1. New test tests/test_m2_strength.py (single-block perturbation, asserts proportional "mismatch 1 px" + clean restore) -> "Ran 1 test ... OK"; deliberate-wrong-input failure seen (the perturbed ref run above, exit 1; ref restored byte-identical, `git status --porcelain` clean apart from the new test). `./verify.sh` -> "== PASS: format, build, tests, clippy, evidence ratchet". CHECKS.md m2-logo bullet updated with the new failure mode. Gotcha: wrapping the expected-failure probe in `set -e` aborted the script at m2's exit 1 before the restore ran — restored manually and verified with cmp; do that probe without set -e around the failing command. Conclusion: item stays unchecked for the loop/QA to close per DIRECTION ("M2's closed at 0 mismatch px — its fix item's condition is not met"); next real work is M3 (corax+/flags refs per DIRECTION focus).
- [qa] QA-PASS (fix-audit of M2 check, commit 8323153): every claim independently reproduced; goal met (audit shows the conditional fix item's condition is not met, per DIRECTION; item left unchecked; new strength test guards the ratchet). | ./verify.sh -> "== PASS: format, build, tests, clippy, evidence ratchet" exit 0; sh scripts/evidence.sh -> "evidence: ok (6157 bytes, 1573 non-zero)". | sh scripts/checks/m2.sh -> both logos "0 mismatch px <= 0 / m2: PASS" exit 0; my own curl+cmp of both REFERENCES.md URLs -> "byte-identical to upstream"; PIL audit -> luminance values [106, 196], 0 non-uniform 12x12 blocks. | Discriminative probes (my own, /tmp): inverted frame -> 2048 mismatch, 1px-shifted -> 456, one 12x12 block flipped in a /tmp copy of the ref -> mismatch 1 px (> M2_MAXDIFF 0 => m2 would exit 1); python3 -m unittest tests.test_m2_strength -> 1 test OK. | User-level: chip8-cli --frames 30 --screenshot /tmp/qa-m2/{logo,ibm}.ppm exit 0; PNG view of logo.ppm shows "Timendus' CHIP-8 TEST SUITE" (correct, not blank/garbage). No user-facing CLI/TUI feature changed by this commit (diff = CHECKS.md, NOTES.md, tests/test_m2_strength.py); no bookkeeping slips found.
- [m3] M3 closed: refs `scripts/checks/refs/{corax+,flags}.png` downloaded from the REFERENCES.md URLs (data only, never copied from another project); m3.sh compare switched to the m2 luminance-binarised NEAREST pattern (old RGB-exact compare measured "mismatch 2048 px" on both), 300 frames (4-flags is still drawing at 100: 26 px mismatch, 0 at 200+), corax+ ratchet ceiling 2 px — measured stable at (47,23)/(49,24) across all 64 quirk combinations and 60..5000 frames, so the documented pass screen has no failure marks and this is a ceiling, not a golden of our own output. Keypad leg: the ROM opens with a menu, so the script must select Ex9E first (`10 1 press`/`50 1 release` — a release before frame 50 is missed, measured) and then `100 4 press` toggles exactly the 42 px of key 4's documented cursor block (16,9)-(22,14, from the suite's own `16 9 # 4` + 6-row 0b11111110 cursor data); the old "frame differs somewhere" probe only caught the menu's blinking cursor (4 px at (4,11)), which is NOT a key light. Beep leg: run_headless now prints `beep: sound timer set in 30 of 60 frames (peak 10)` for 7-beep and nothing for a silent ROM. Real output: `sh scripts/checks/m3.sh` -> "m3: 3-corax+ pass screen matches scripts/checks/refs/corax+.png (2 px <= 2) / m3: 4-flags pass screen matches scripts/checks/refs/flags.png (0 px <= 0) / m3: 6-keypad lights key 4 at its documented cursor block (16,9)-(22,14) / m3: 7-beep exposes the beep flag / m3: quirks defaults documented / m3: PASS" exit 0; `./verify.sh` -> "== PASS: format, build, tests, clippy, evidence ratchet"; `python3 -m unittest discover -s tests` -> "Ran 13 tests ... OK". TDD: chip8-cli/tests/beep_report.rs red on the pre-change code ("7-beep headless output reports no beep flag"), green after; tests/test_m3_refs.py 3 tests red on the pre-fix m3.sh ("mismatch 2048 px"), green after. Deliberate failures seen: M3_MAXDIFF=0 -> "3-corax+ mismatch 2 px" exit 1; solid-white flags.png -> exit 1; inert key-0 script -> "changed pixels outside the documented cursor block: [(24, 23), ...]" exit 1. Dead ends: the 6-keypad menu swallows a bare press (no release) — the marker that appears is the blinking cursor, not a selected test; PC tracing (scratch crate, chip8-core public API) showed the menu never reaches 0x354 until the press is held ~40 frames.
- [qa] QA-PASS (M3 increment: commits 71f04f8, 9e861c9, 7d6243c) — all claims true, goal met, no bookkeeping slips. | 1. ./verify.sh -> "== PASS: format, build, tests, clippy, evidence ratchet" exit 0 (evidence "ok (6157 bytes, 1573 non-zero)"); sh scripts/checks/m3.sh -> all five claimed lines incl. "3-corax+ ... (2 px <= 2)", "4-flags ... (0 px <= 0)", "6-keypad lights key 4 at its documented cursor block (16,9)-(22,14)", "7-beep exposes the beep flag", "m3: PASS" exit 0; python3 -m unittest discover -s tests -> "Ran 13 tests ... OK". | 2. Provenance/independence: curl+cmp of both REFERENCES.md URLs -> refs byte-identical to upstream; my own /tmp scratch crate over all 64 quirk combos x frames 60..5000 -> corax+ mismatch set exactly {(47,23),(49,24)} (only set), flags@300=0 in every combo; flags@100=26 / @200=0 reproduced; M3_MAXDIFF=0 -> "3-corax+ mismatch 2 px ... > M3_MAXDIFF 0" exit 1. | 3. Beep behaviour change real: 7-beep headless prints "beep: sound timer set in 30 of 60 frames (peak 10)", silent ROM prints nothing; /tmp repo copy with pre-fix input.rs -> beep_report test FAILED (red), at HEAD -> "2 passed" (green). | 4. User-level: --help exit 0 documents flags; PNG views of m3 evidence frames show the documented pass screens (corax+ rows 1PPPP..FPPPP + version; flags HAPPY/CAREFUL/OTHER + 14.3), not blank/garbage; pty run `chip8-cli --tui roms/6-keypad.ch8` + 'a'/Esc -> exit 0, 202 half-block glyphs, 17 redraws, terminal restored.
- [m4] M4 increment done: `evidence.min` raised 1 -> 1500 (logo frame measures 1573 non-zero bytes; DIRECTION example was >= 1000). TDD: tests/test_evidence_ratchet.py red on the pre-change tree ("evidence.min is 1: not a meaningful raise-only floor"), 2/2 green after; gate can fail — floor above the measured count -> evidence.sh exit 1 (test 2, floor restored; m4.sh trap does the same in-repo). Real output: `sh scripts/evidence.sh && ./verify.sh` -> "evidence: ok (6157 bytes, 1573 non-zero)" / "== PASS: format, build, tests, clippy, evidence ratchet", exit 0; `sh scripts/checks/m4.sh` -> "m4: PASS"; `cat evidence.min` -> 1500; `python3 -m unittest discover -s tests` -> "Ran 15 tests ... OK". CHECKS.md evidence-ratchet/m4-evidence-gate bullets updated (floor now meaningful). Next per DIRECTION: M5 — create keys.txt (paddle A/D) and prove the paddle region moves.
