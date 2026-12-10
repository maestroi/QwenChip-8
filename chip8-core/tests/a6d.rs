//! A6d gate tests: `CXNN` random.
//!
//! Expected behaviour from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! "CXNN: Random — generates a random number, binary ANDs it with the
//! value NN and stores the result in VX"). The random source is not
//! pinned to exact values (the guide specifies none), so the assertions
//! are structural and still discriminate against the old nop: a nop
//! leaves VX untouched, which fails the mask/zero/variation checks below.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// Pre-set VX to `init` with 6XNN, then run the CXNN op; returns the machine.
fn run_cxnn_op(op: u16, x: u8, init: u8) -> Machine {
    let rom = [0x60 | x, init, (op >> 8) as u8, (op & 0xFF) as u8];
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(2);
    m
}

#[test]
fn op_cxnn_masks_result_with_nn() {
    // V1 = 0xFF, then C1 0F: V1 must become random & 0x0F — the high
    // nibble is always 0. A nop leaves 0xFF (high nibble F) -> fails.
    let m = run_cxnn_op(0xC10F, 1, 0xFF);
    assert_eq!(
        m.v(1) & 0xF0,
        0x00,
        "CXNN must AND the random byte with NN (0x0F): high nibble of V1 must be 0"
    );
}

#[test]
fn op_cxnn_nn_zero_forces_zero() {
    // V2 = 0xAB, then C2 00: V2 must be random & 0x00 = 0. A nop leaves
    // 0xAB -> fails.
    let m = run_cxnn_op(0xC200, 2, 0xAB);
    assert_eq!(
        m.v(2),
        0x00,
        "CXNN with NN=0 must force V2 to 0 (random & 0x00)"
    );
}

#[test]
fn op_cxnn_sequence_varies() {
    // Eight C0 FF draws: the random source must not be constant. A nop
    // (or a constant) gives eight identical values -> fails.
    let rom = [
        0xC0u8, 0xFF, 0xC0, 0xFF, 0xC0, 0xFF, 0xC0, 0xFF, 0xC0, 0xFF, 0xC0, 0xFF, 0xC0, 0xFF, 0xC0,
        0xFF,
    ];
    let mut m = Machine::new(&rom, Quirks::default());
    let mut seen = [0u8; 8];
    for slot in seen.iter_mut() {
        m.run_cycles(1);
        *slot = m.v(0);
    }
    let mut distinct = 0;
    for (idx, val) in seen.iter().enumerate() {
        if !seen[..idx].contains(val) {
            distinct += 1;
        }
    }
    assert!(
        distinct >= 2,
        "CXNN draws must vary (random, not constant/nop): got {seen:?}"
    );
}

#[test]
fn op_cxnn_writes_only_vx() {
    // V3 = 0x77 stays untouched; V4 = 0xFF is pre-set high so the mask
    // assert is red on the nop (which leaves 0xFF). C4 0F writes only V4.
    let rom = [0x63, 0x77, 0x64, 0xFF, 0xC4, 0x0F];
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(3);
    assert_eq!(
        m.v(3),
        0x77,
        "CXNN must not touch any register other than VX"
    );
    assert_eq!(
        m.v(4) & 0xF0,
        0x00,
        "CXNN must mask V4 with NN=0x0F (nop leaves 0xFF -> fails)"
    );
}

#[test]
fn op_cxnn_advances_pc() {
    let rom = [0xC1, 0x2A];
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(1);
    assert_eq!(
        m.pc(),
        ROM_BASE + 2,
        "CXNN is a normal instruction: PC advances by 2"
    );
}
