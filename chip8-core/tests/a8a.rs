//! A8a gate tests: `EX9E`/`EXA1` keypad polling in `cpu.rs`.
//!
//! Expected behaviour from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! EX9E skips one instruction if the key corresponding to the value in
//! VX is pressed; EXA1 skips if it is NOT pressed; the keypad is
//! hexadecimal, valid key values are 0-F). The machine keypad is driven
//! through `Machine::set_key` (ARCHITECTURE interface).
//!
//! Against the old code (EXNN is a nop): no skip ever happens, so the
//! skip asserts fail with wrong PC values / wrong register values.
//! The "does not skip" tests are guards that pass on both old and new
//! code; they discriminate against an implementation that skips
//! unconditionally.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// ROM: `64 04` (V4 = 4), then the poll `E4 9E` / `E4 A1` as `poll`,
/// then `70 01` (V0 += 1) as the instruction the poll may skip.
fn rom_with(poll: [u8; 2]) -> Vec<u8> {
    vec![0x64, 0x04, poll[0], poll[1], 0x70, 0x01]
}

#[test]
fn ex9e_skips_when_key_pressed() {
    // V4 = 4, key 4 pressed: EX9E must skip -> PC ends past the
    // `70 01`. Fetch already advanced PC to ROM_BASE + 4; the skip
    // adds 2 more. Old code (nop): PC stops at ROM_BASE + 4.
    let rom = rom_with([0xE4, 0x9E]);
    let mut m = Machine::new(&rom, Quirks::default());
    m.set_key(4, true);
    m.run_cycles(2);
    assert_eq!(
        m.pc(),
        ROM_BASE + 6,
        "EX9E must skip when key V4 is pressed (nop: PC stops at 0x204)"
    );
}

#[test]
fn ex9e_does_not_skip_when_key_released() {
    // Guard: no key pressed -> no skip; PC stops at ROM_BASE + 4
    // (fetch advanced it past the poll).
    let rom = rom_with([0xE4, 0x9E]);
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(2);
    assert_eq!(
        m.pc(),
        ROM_BASE + 4,
        "EX9E must not skip when no key is pressed"
    );
}

#[test]
fn exa1_skips_when_key_not_pressed() {
    // V4 = 4, key 4 NOT pressed: EXA1 must skip. Old code (nop): PC
    // stops at ROM_BASE + 4.
    let rom = rom_with([0xE4, 0xA1]);
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(2);
    assert_eq!(
        m.pc(),
        ROM_BASE + 6,
        "EXA1 must skip when the key is not pressed (nop: PC stops at 0x204)"
    );
}

#[test]
fn exa1_does_not_skip_when_pressed() {
    // Guard: key pressed -> EXA1 must not skip (PC at ROM_BASE + 4).
    let rom = rom_with([0xE4, 0xA1]);
    let mut m = Machine::new(&rom, Quirks::default());
    m.set_key(4, true);
    m.run_cycles(2);
    assert_eq!(
        m.pc(),
        ROM_BASE + 4,
        "EXA1 must not skip when the key is pressed"
    );
}

#[test]
fn ex9e_ignores_a_different_key() {
    // V4 polls key 4; only key 5 is pressed -> no skip (PC at
    // ROM_BASE + 4).
    let rom = rom_with([0xE4, 0x9E]);
    let mut m = Machine::new(&rom, Quirks::default());
    m.set_key(5, true);
    m.run_cycles(2);
    assert_eq!(
        m.pc(),
        ROM_BASE + 4,
        "EX9E must ignore a press of a different key"
    );
}

#[test]
fn ex9e_skip_observed_in_a_register() {
    // Behavioural (not just PC): ROM = V4=4, EX9E, `60 FF` (V0 = 255).
    // Key 4 pressed -> the V0 = FF is skipped, V0 stays 0. Old code
    // (nop): V0 becomes 255.
    let mut m = Machine::new(&[0x64, 0x04, 0xE4, 0x9E, 0x60, 0xFF], Quirks::default());
    m.set_key(4, true);
    m.run_cycles(3);
    assert_eq!(
        m.v(0),
        0,
        "EX9E must skip the V0=FF instruction when key 4 is pressed (nop: V0 = 255)"
    );
}

#[test]
fn exa1_runs_next_when_pressed() {
    // Guard (behavioural): key pressed -> EXA1 executes the next
    // instruction, V0 becomes 255.
    let mut m = Machine::new(&[0x64, 0x04, 0xE4, 0xA1, 0x60, 0xFF], Quirks::default());
    m.set_key(4, true);
    m.run_cycles(3);
    assert_eq!(
        m.v(0),
        0xFF,
        "EXA1 with the key pressed must execute the next instruction"
    );
}

#[test]
fn out_of_range_key_is_ignored() {
    // set_key(16, true) must be ignored: polling key 0 (V0 = 0) must
    // not see a press. A wrapping implementation (16 % 16 = 0) would
    // wrongly skip.
    let mut m = Machine::new(&[0x64, 0x00, 0xE0, 0x9E, 0x70, 0x01], Quirks::default());
    m.set_key(0x10, true);
    m.run_cycles(2);
    assert_eq!(
        m.pc(),
        ROM_BASE + 4,
        "set_key(16, ..) must be ignored (wrapping bug: EX9E skips)"
    );
}

#[test]
fn press_then_release_between_polls() {
    // ROM: 0x200 `64 04` (V4=4); 0x202 `E4 9E` (poll); 0x204 `60 FF`;
    // 0x206 `12 00` (jump 0x200). With the key held, every poll skips
    // the jump's fall-through: 6 cycles return PC to 0x200. Release,
    // then 2 more cycles: the poll must now see the release and NOT
    // skip (PC at 0x204, about to run `60 FF`).
    let mut m = Machine::new(
        &[0x64, 0x04, 0xE4, 0x9E, 0x60, 0xFF, 0x12, 0x00],
        Quirks::default(),
    );
    m.set_key(4, true);
    m.run_cycles(6);
    assert_eq!(
        m.pc(),
        ROM_BASE,
        "sanity: with the key held the poll loop must spin (each poll skips)"
    );
    m.set_key(4, false);
    m.run_cycles(2);
    assert_eq!(
        m.pc(),
        ROM_BASE + 4,
        "the released key must be observed (held: EX9E skips to 0x206)"
    );
}
