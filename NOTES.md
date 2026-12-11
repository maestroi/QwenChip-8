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
not golden). Phase 0.5 checks harness (scripts/checks.sh + m1..m8) is next.