# HINTS.md — investigator findings per increment (read before working the increment)

## 2.12c-iii-d-4a

Row 5 (shift) red-first test: NEW file `chip8-core/tests/shift_vy_into_vx.rs`.
Both attempts failed; the diagnosis below was verified end-to-end in a scratch
copy (`/tmp/opencode/d4a-inv`, real tree untouched).

### (1) Root cause

- **Attempt 1** (NOTES.md:21, openloop.log 06:04): the test file referenced
  `Quirks::shift_vy_into_vx` before the field existed → `error[E0609]` ×3 →
  the verify command could not compile → attempt failed. FIXED by d-4pre-1:
  the field exists now — `chip8-core/src/lib.rs:27` (`pub shift_vy_into_vx: bool`),
  default `false` at `lib.rs:38`, and `chip8-core/tests/quirks_config.rs:29`
  (`shift_vy_into_vx: mask & 0x20 != 0`) already fills it in `quirks_of()`.
  Do NOT re-add any of these.
- **Attempt 2** (NOTES.md:36, openloop.log 06:19): the file compiled and produced
  exactly the intended runtime red — `test result: FAILED. 1 passed; 2 failed` —
  and the attempt was STILL marked failed. The harness runs the increment's
  verify command (`cargo test -p chip8-core --test shift_vy_into_vx`) at session
  end; a non-zero exit marks the attempt failed (the failure signature recorded
  in NOTES.md is verbatim that command's output). PLAN d-4a says "Run ... ONCE,
  log the RED ... No src edits", so a spec-following session necessarily ends
  RED ⇒ guaranteed failure. Attempt 2's uncommitted test file was discarded
  (tree is clean; no commit ever touched the file).
- **Root cause: PLAN d-4a is mis-scoped.** It is the only red-only increment in
  the loop's history; every green increment in openloop.log follows
  session → review ("tdd: red on old source as required") → qa → green, i.e.
  red→GREEN inside one session. d-4a can only pass by ending green, and green is
  impossible without the flag wiring, because the `0x8` match arms `6 =>`
  (`lib.rs:195-201`) and `0xE =>` (`lib.rs:202-208`) ignore
  `shift_vy_into_vx` — any quirk-ON behaviour test is red until those arms are
  edited. That wiring is d-4b's edit (its "add the field" text is stale — the
  field already landed in d-4pre-1). **Do d-4a + d-4b's wiring together,
  red→green in one session.** Default stays `false` (d-5 flips it); leave d-4b
  unticked and record in NOTES.md that its wiring landed under d-4a so the lead
  can re-scope.

### (2) Exact edit

**Edit 1 — NEW file `chip8-core/tests/shift_vy_into_vx.rs`** (full content; it
must end with a trailing newline or `cargo fmt --all --check` fails):

```rust
// 2.12c-iii-d-4a: the shift Vy-into-Vx quirk — 5-quirks result row 5 ("shift").
// NOTES 2.12c-iii-c: our 8xy6/8xyE arms ALWAYS shift Vx into Vx, so the ROM
// reports "X into X" (row 5 ON) while the suite's documented screen reports the
// Vy-into-Vx dimension (ref OFF). shift_vf_reset (VF=0 vs LSB) is the wrong
// dimension (NOTES iii-c). Semantics pinned here (d-5 flips the default; this
// increment only wires the flag, default stays false): with the quirk ON,
// 8xy6/8xyE shift Vy into Vx (Vx = Vy>>1 / Vy<<1) and leave VF untouched.
use chip8_core::Emulator;

/// Run 0x8126 (8x16, x=1 y=2) with the quirk set; returns (V1, V2, VF).
fn shr_vx_vy(quirk: bool) -> (u8, u8, u8) {
    let mut emu = Emulator::new();
    emu.quirks.shift_vy_into_vx = quirk;
    emu.v[1] = 0x05;
    emu.v[2] = 0x8A;
    emu.v[0xF] = 0x77;
    emu.memory[0x200] = 0x81;
    emu.memory[0x201] = 0x26;
    emu.step();
    (emu.v[1], emu.v[2], emu.v[0xF])
}

#[test]
fn shr_8xy6_shifts_vy_into_vx_when_quirk_on() {
    let (vx, vy, vf) = shr_vx_vy(true);
    assert_eq!(
        (vx, vy, vf),
        (0x45, 0x8A, 0x77),
        "quirk ON: V1 = V2 >> 1, V2 and VF untouched"
    );
}

#[test]
fn shl_8xye_shifts_vy_into_vx_when_quirk_on() {
    let mut emu = Emulator::new();
    emu.quirks.shift_vy_into_vx = true;
    emu.v[1] = 0x05;
    emu.v[2] = 0xC3;
    emu.v[0xF] = 0x77;
    emu.memory[0x200] = 0x81;
    emu.memory[0x201] = 0x2E; // 8x1E: x=1, y=2
    emu.step();
    assert_eq!(
        (emu.v[1], emu.v[2], emu.v[0xF]),
        (0x86, 0xC3, 0x77),
        "quirk ON: V1 = V2 << 1, V2 and VF untouched"
    );
}

#[test]
fn shl_8xye_leaves_vf_untouched_when_y_is_vf() {
    // 8x1E with y=F: the source IS VF; VF must stay untouched.
    let mut emu = Emulator::new();
    emu.quirks.shift_vy_into_vx = true;
    emu.v[1] = 0x05;
    emu.v[0xF] = 0x8A;
    emu.memory[0x200] = 0x81;
    emu.memory[0x201] = 0xFE;
    emu.step();
    assert_eq!(
        (emu.v[1], emu.v[0xF]),
        (0x14, 0x8A),
        "quirk ON: V1 = VF << 1, VF untouched even when VF is the source"
    );
}

#[test]
fn shr_8xy6_keeps_shifting_vx_into_vx_when_quirk_off() {
    // Default-OFF regression pin (passes pre-wiring too): old VIP behaviour.
    let (vx, vy, vf) = shr_vx_vy(false);
    assert_eq!(
        (vx, vy, vf),
        (0x02, 0x8A, 0x01),
        "quirk OFF: V1 = V1 >> 1, VF = old LSB (4-flags golden pins this)"
    );
}
```

**Edit 2 — `chip8-core/src/lib.rs`, the `0x8` match arms at lines 195-208**
(before/after exactly as applied and verified in the scratch copy; nothing
else in lib.rs changes — the field/default already exist).

Before (lib.rs:195-208):

```rust
                        6 => {
                            // 8xy6 (Cowgod): Vx >>= 1; VF = old LSB, or 0 with
                            // the shift_vf_reset quirk.
                            let lsb = self.v[x] & 1;
                            self.v[x] >>= 1;
                            self.v[0xF] = if self.quirks.shift_vf_reset { 0 } else { lsb };
                        }
                        0xE => {
                            // 8xyE (Cowgod): Vx <<= 1; VF = old MSB, or 0 with
                            // the shift_vf_reset quirk.
                            let msb = self.v[x] >> 7;
                            self.v[x] <<= 1;
                            self.v[0xF] = if self.quirks.shift_vf_reset { 0 } else { msb };
                        }
```

After:

```rust
                        6 => {
                            // 8xy6 (Cowgod): Vx >>= 1; VF = old LSB, or 0 with
                            // the shift_vf_reset quirk. With shift_vy_into_vx
                            // (5-quirks row 5) the source is Vy: Vx = Vy >> 1,
                            // VF untouched.
                            if self.quirks.shift_vy_into_vx {
                                self.v[x] = self.v[y] >> 1;
                            } else {
                                let lsb = self.v[x] & 1;
                                self.v[x] >>= 1;
                                self.v[0xF] = if self.quirks.shift_vf_reset { 0 } else { lsb };
                            }
                        }
                        0xE => {
                            // 8xyE (Cowgod): Vx <<= 1; VF = old MSB, or 0 with
                            // the shift_vf_reset quirk. With shift_vy_into_vx
                            // the source is Vy: Vx = Vy << 1, VF untouched.
                            if self.quirks.shift_vy_into_vx {
                                self.v[x] = self.v[y] << 1;
                            } else {
                                let msb = self.v[x] >> 7;
                                self.v[x] <<= 1;
                                self.v[0xF] = if self.quirks.shift_vf_reset { 0 } else { msb };
                            }
                        }
```

(Arm bodies at 28 spaces, `if` bodies at 32 — match the surrounding code;
run `cargo fmt --all` afterwards.)

**Do NOT:** re-add the Quirks field/default (`lib.rs:27/38` exist), touch
`quirks_config.rs` (line 29 already sets the flag from bit 0x20), flip the
default (d-5), edit `CHECKS.md` (that is d-4c), edit `shift_shr.rs`/`shift_shl.rs`
(verified green with the wiring), or re-record any golden.

### (3) Verify commands and expected output (all run in the scratch copy)

1. TDD red — write Edit 1 only, then `cargo test -p chip8-core --test shift_vy_into_vx`:
   `test result: FAILED. 1 passed; 3 failed; ...` — the 3 quirk-ON tests fail for
   the INTENDED reason (arms ignore the flag: e.g. shr ON gives `(2, 138, 1)` =
   old Vx>>1 + LSB-in-VF instead of `(69, 138, 119)`), the quirk-OFF pin passes.
   NOT E0609 (field exists). Paste the red into NOTES.md.
2. Apply Edit 2, re-run the same command: `test result: ok. 4 passed; 0 failed`.
   (The review step reproduces the red by reverting Edit 2 in a /tmp copy —
   verified: that copy fails 3/4.)
3. `cargo test --workspace` → 42 `test result: ok` suites (was 41), 0 FAILED.
4. `cargo fmt --all` then `./verify.sh` → `evidence: OK nonblank=1560 >=
   evidence.min=1560` / `verify: OK`; clippy `--all-targets -- -D warnings` clean.
5. `bash scripts/check-milestones.sh` → rc=1 with exactly the 4 parked FAILs
   (M4 result golden stale 98% + M7 br8kout + M7 danm8ku + M8 tui) — unchanged.
   No golden impact: default OFF keeps the old code path, verified in the copy —
   5-quirks body run byte-identical to the real tree's run, 4-flags run
   byte-identical to `roms/ref/4-flags.ppm`; the result golden stays
   stale-by-design (differ at byte 1310) until d-5 re-records at 0 diff.
6. Commit Edit 1 + Edit 2 + NOTES.md (+ tick PLAN d-4a with a Done note
   recording the d-4b merge and that the default stays false). Do NOT re-claim
   M4 quirks: row 5 only matches the ref after d-5 flips the default.

### (4) Pitfalls and dead ends (from NOTES.md / LESSONS.md — avoid all)

- NEVER end the session with the test red — the harness gate fails the attempt
  on a non-zero verify command; that is precisely what killed attempt 2
  (NOTES.md:36). Red must be logged mid-session, then wired green.
- NEVER write a test referencing a field that doesn't exist (E0609 killed
  attempt 1, NOTES.md:21); `shift_vy_into_vx` exists now — the red must be a
  runtime assert (LESSONS.md "Mistakes/dead ends").
- PLAN d-4a's "expect error[E0609]" is stale (field landed in d-4pre-1):
  follow the tree and note the contradiction (LESSONS.md convention).
- Do NOT flip the default to true (PLAN d-4a: "no default flip (d-5)"; the
  row-5 default flip + golden re-record at 0 sampled-px diff vs quirks.png is
  d-5's job; re-recording `roms/ref/5-quirks-result.ppm` early is forbidden).
- Keep the `shift_vf_reset` semantics untouched inside the `else` branch —
  the 4-flags golden pins it OFF and `quirks_config.rs`'s
  `shift_quirk_flip_changes_flags_screen` test must stay green (verified).
- x==F / y==F edges: with the quirk ON, VF stays untouched even when y==F
  (test 3 pins 8x1E with y=F); the old arms read LSB/MSB BEFORE shifting —
  keep that ordering in the else branch. `u8 << 1` drops the top bit (no
  overflow panic), same as the old `<<= 1`.
- Test program goes at 0x200/0x201 (pc starts 0x200); never use 0x050..0x0A0
  (fontset writes there — LESSONS.md).
- The new file must end with a trailing newline (the only fmt issue found in
  the copy; `cargo fmt --all` fixes it — run fmt before verify).
- Context cap ~100k killed the combined d-4: read lib.rs only at offsets
  ~10-45 and ~160-215, never whole; do NOT re-run recorded probes (3.1b key
  sweep, 2.12b 16-mask, ii/iii quirks + golden runs, band dumps — LESSONS.md);
  the golden-impact question is already answered by the copy runs above.
- Do NOT duplicate `quirks_shift_vy_field.rs` (d-4pre-1 already pins field
  existence/default/settability via `shift_vy_into_vx_is_settable`); this file
  pins BEHAVIOUR.
- Do not tick d-4b or re-scope PLAN beyond the d-4a Done note — leave d-4b
  for the lead/curate step.