//! A7a gate tests: the timer opcodes `FX15` / `FX18` / `FX07` and the
//! beep flag.
//!
//! Expected behaviour from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! "FX07 sets VX to the current value of the delay timer; FX15 sets the
//! delay timer to the value in VX; FX18 sets the sound timer to the value
//! in VX. There's no instruction to read the sound timer; it will make a
//! beeping sound as long as it's above 0"). The delay timer is observed
//! through an FX07 read-back; the sound timer only through `beep()`.
//! Against the old nops: FX15/FX18 leave both timers at 0 and FX07 leaves
//! VX untouched, so the read-back asserts fail with wrong values.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// Run a ROM made of fixed 2-byte opcodes; returns the machine.
fn run_rom(rom: &[u8], cycles: u32) -> Machine {
    let mut m = Machine::new(rom, Quirks::default());
    m.run_cycles(cycles);
    m
}

#[test]
fn op_fx15_then_fx07_reads_delay_back() {
    // V0 = 0x2A, FX15 (delay := 0x2A), V0 = 0, FX07 (V0 := delay):
    // V0 must read back 0x2A. Old nops: FX15 stores nothing, FX07 leaves
    // V0 at 0 -> left: 0 right: 42.
    let m = run_rom(&[0x60, 0x2A, 0xF0, 0x15, 0x60, 0x00, 0xF0, 0x07], 4);
    assert_eq!(
        m.v(0),
        0x2A,
        "FX07 must read the delay timer FX15 stored (nop: 0)"
    );
}

#[test]
fn op_fx07_reads_zero_when_delay_unset() {
    // V0 = 0x99, FX07 on a fresh machine: the delay timer is 0, so V0
    // must become 0. Old nop leaves 0x99 -> left: 153 right: 0.
    let m = run_rom(&[0x60, 0x99, 0xF0, 0x07], 2);
    assert_eq!(
        m.v(0),
        0x00,
        "FX07 must overwrite VX with the delay timer (0 when unset)"
    );
}

#[test]
fn op_fx15_last_write_wins() {
    // Two FX15 stores (0x11 then 0x22); the read-back must give the last
    // one. Old nops: 0 -> fails.
    let m = run_rom(
        &[
            0x60, 0x11, 0xF0, 0x15, 0x60, 0x22, 0xF0, 0x15, 0x60, 0x00, 0xF0, 0x07,
        ],
        6,
    );
    assert_eq!(
        m.v(0),
        0x22,
        "FX15 must store the latest VX into the delay timer"
    );
}

#[test]
fn op_fx15_does_not_modify_vx() {
    // Guard: FX15 reads VX, it must not write it back.
    let m = run_rom(&[0x60, 0x3C, 0xF0, 0x15], 2);
    assert_eq!(m.v(0), 0x3C, "FX15 must not modify VX itself");
}

#[test]
fn op_fx18_beep_follows_vx() {
    // V0 = 5, FX18 -> beep flag on; V0 = 0, FX18 -> off again (the sound
    // timer beeps "as long as it's above 0"). Old state: beep() false
    // throughout -> first assert fails "left: false right: true".
    let rom = [0x60, 0x05, 0xF0, 0x18, 0x60, 0x00, 0xF0, 0x18];
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(2); // 60 05, F0 18
    assert!(m.beep(), "FX18 with VX > 0 must set the beep flag");
    m.run_cycles(2); // 60 00, F0 18
    assert!(!m.beep(), "FX18 with VX = 0 must clear the beep flag");
}

#[test]
fn op_fx18_does_not_touch_delay_timer() {
    // FX15 stores 0x2A into the delay timer, FX18 (sound) must not change
    // it: read-back still 0x2A. Discriminates against a merged-timer bug.
    let m = run_rom(
        &[
            0x60, 0x2A, 0xF0, 0x15, 0x60, 0x07, 0xF0, 0x18, 0x60, 0x00, 0xF0, 0x07,
        ],
        6,
    );
    assert_eq!(
        m.v(0),
        0x2A,
        "FX18 must not touch the delay timer FX07 reads"
    );
}

#[test]
fn op_fx07_advances_pc() {
    let m = run_rom(&[0xF0, 0x07], 1);
    assert_eq!(
        m.pc(),
        ROM_BASE + 2,
        "FX07 is a normal instruction: PC advances by 2"
    );
}
