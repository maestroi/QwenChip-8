//! A3 gate tests: `3XNN`, `4XNN`, `5XY0`, `9XY0` (Group A, conditional skips).
//!
//! Expected values from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! 3XNN skips iff Vx==NN, 4XNN skips iff Vx!=NN, 5XY0 skips iff Vx==Vy,
//! 9XY0 skips iff Vx!=Vy). The ibm-logo trace is linear (no conditionals),
//! so the skip is proven by whether the following `7XNN` executes.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

#[test]
fn op_3xnn_skips_when_vx_equals_nn() {
    // V0=5; 3005 (V0==5 -> skip); 7003 must be skipped -> V0 stays 5.
    let mut m = Machine::new(&[0x60, 0x05, 0x30, 0x05, 0x70, 0x03], Quirks::default());
    m.run_cycles(2);
    assert_eq!(
        m.v(0),
        5,
        "3XNN must skip 7XNN when Vx==NN (V0 stays 5, not 8)"
    );
    assert_eq!(
        m.pc(),
        ROM_BASE + 6,
        "skip advances PC past the next instruction"
    );
}

#[test]
fn op_3xnn_does_not_skip_when_vx_differs() {
    // V0=5; 3004 (V0!=5 -> no skip); 7003 executes -> V0=8.
    let mut m = Machine::new(&[0x60, 0x05, 0x30, 0x04, 0x70, 0x03], Quirks::default());
    m.run_cycles(3);
    assert_eq!(m.v(0), 8, "3XNN must not skip when Vx!=NN (7XNN runs)");
    assert_eq!(
        m.pc(),
        ROM_BASE + 6,
        "three 2-byte instructions advance PC by 6"
    );
}

#[test]
fn op_4xnn_skips_when_vx_differs() {
    // V0=5; 4004 (V0!=5 -> skip); 7003 skipped -> V0 stays 5.
    let mut m = Machine::new(&[0x60, 0x05, 0x40, 0x04, 0x70, 0x03], Quirks::default());
    m.run_cycles(3);
    assert_eq!(m.v(0), 5, "4XNN must skip when Vx!=NN");
}

#[test]
fn op_4xnn_does_not_skip_when_vx_equals() {
    // V0=5; 4005 (V0==5 -> no skip); 7003 executes -> V0=8.
    let mut m = Machine::new(&[0x60, 0x05, 0x40, 0x05, 0x70, 0x03], Quirks::default());
    m.run_cycles(3);
    assert_eq!(m.v(0), 8, "4XNN must not skip when Vx==NN");
}

#[test]
fn op_5xy0_skips_when_vx_equals_vy() {
    // V1=5, V2=5; 5120 (V1==V2 -> skip); 7103 skipped -> V1 stays 5.
    let mut m = Machine::new(
        &[0x61, 0x05, 0x62, 0x05, 0x51, 0x20, 0x71, 0x03],
        Quirks::default(),
    );
    m.run_cycles(4);
    assert_eq!(m.v(1), 5, "5XY0 must skip when Vx==Vy");
}

#[test]
fn op_5xy0_does_not_skip_when_vx_differs() {
    // V1=5, V2=6; 5120 (V1!=V2 -> no skip); 7103 executes -> V1=8.
    let mut m = Machine::new(
        &[0x61, 0x05, 0x62, 0x06, 0x51, 0x20, 0x71, 0x03],
        Quirks::default(),
    );
    m.run_cycles(4);
    assert_eq!(m.v(1), 8, "5XY0 must not skip when Vx!=Vy");
}

#[test]
fn op_9xy0_skips_when_vx_differs() {
    // V1=5, V2=6; 9120 (V1!=V2 -> skip); 7103 skipped -> V1 stays 5.
    let mut m = Machine::new(
        &[0x61, 0x05, 0x62, 0x06, 0x91, 0x20, 0x71, 0x03],
        Quirks::default(),
    );
    m.run_cycles(4);
    assert_eq!(m.v(1), 5, "9XY0 must skip when Vx!=Vy");
}

#[test]
fn op_9xy0_does_not_skip_when_vx_equals() {
    // V1=5, V2=5; 9120 (V1==V2 -> no skip); 7103 executes -> V1=8.
    let mut m = Machine::new(
        &[0x61, 0x05, 0x62, 0x05, 0x91, 0x20, 0x71, 0x03],
        Quirks::default(),
    );
    m.run_cycles(4);
    assert_eq!(m.v(1), 8, "9XY0 must not skip when Vx==Vy");
}

#[test]
fn op_5xy1_is_still_a_nop_until_a6a() {
    // Proves the 5XY0 arm is not over-broad: 5XY1 must not skip.
    let mut m = Machine::new(
        &[0x61, 0x05, 0x62, 0x05, 0x51, 0x21, 0x71, 0x03],
        Quirks::default(),
    );
    m.run_cycles(4);
    assert_eq!(
        m.v(1),
        8,
        "5XY1 is unimplemented; the 5XY0 arm must not fire"
    );
}
