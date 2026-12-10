//! A6b gate tests: `8XY4` (add), `8XY5`/`8XY7` (subtract) with VF flags.
//!
//! Expected values from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! 8XY4 sets VX = VX + VY and sets VF (carry) when the result is larger
//! than 255, clearing VF otherwise; 8XY5 sets VX = VX - VY and sets VF
//! to 1 when there is NO borrow (VX >= VY), 0 on borrow; 8XY7 sets
//! VX = VY - VX with the same no-borrow VF rule; VY is never affected).

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// V0=a, V1=b, then the 8XY op under test. V2/VF start at 0.
fn run_arith_op(op: u16, a: u8, b: u8) -> Machine {
    let rom = [0x60, a, 0x61, b, (op >> 8) as u8, (op & 0xFF) as u8];
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(3);
    m
}

#[test]
fn op_8xy4_add_sets_vx_and_clears_vf_without_carry() {
    // 0x0C + 0x03 = 0x0F, no carry -> VF = 0. V1 untouched.
    let m = run_arith_op(0x8014, 0x0C, 0x03);
    assert_eq!(
        m.v(0),
        0x0F,
        "8XY4 must set V0 = V0 + V1 (0x0C+0x03 = 0x0F)"
    );
    assert_eq!(m.v(1), 0x03, "8XY4 must not affect VY");
    assert_eq!(m.v(15), 0x00, "8XY4 must clear VF when there is no carry");
}

#[test]
fn op_8xy4_add_sets_vf_on_carry() {
    // 0xFF + 0x01 = 0x100 -> wraps to 0x00, carry -> VF = 1.
    let m = run_arith_op(0x8014, 0xFF, 0x01);
    assert_eq!(m.v(0), 0x00, "8XY4 result must wrap to 0x00 on overflow");
    assert_eq!(
        m.v(15),
        0x01,
        "8XY4 must set VF = 1 when the result overflows 8 bits"
    );
}

#[test]
fn op_8xy5_sub_sets_vx_and_vf_without_borrow() {
    // 0x0C - 0x03 = 0x09, no borrow -> VF = 1. V1 untouched.
    let m = run_arith_op(0x8015, 0x0C, 0x03);
    assert_eq!(
        m.v(0),
        0x09,
        "8XY5 must set V0 = V0 - V1 (0x0C-0x03 = 0x09)"
    );
    assert_eq!(m.v(1), 0x03, "8XY5 must not affect VY");
    assert_eq!(
        m.v(15),
        0x01,
        "8XY5 must set VF = 1 when there is no borrow"
    );
}

#[test]
fn op_8xy5_sub_clears_vf_on_borrow() {
    // 0x03 - 0x0C borrows -> wraps to 0xF7, VF = 0.
    let m = run_arith_op(0x8015, 0x03, 0x0C);
    assert_eq!(m.v(0), 0xF7, "8XY5 result must wrap when borrowing");
    assert_eq!(
        m.v(15),
        0x00,
        "8XY5 must clear VF when the subtraction borrows"
    );
}

#[test]
fn op_8xy7_sub_sets_vx_to_vy_minus_vx_and_vf_without_borrow() {
    // VY - VX = 0x0C - 0x03 = 0x09, no borrow -> VF = 1. V1 untouched.
    let m = run_arith_op(0x8017, 0x03, 0x0C);
    assert_eq!(
        m.v(0),
        0x09,
        "8XY7 must set V0 = V1 - V0 (0x0C-0x03 = 0x09)"
    );
    assert_eq!(m.v(1), 0x0C, "8XY7 must not affect VY");
    assert_eq!(
        m.v(15),
        0x01,
        "8XY7 must set VF = 1 when there is no borrow"
    );
}

#[test]
fn op_8xy7_sub_clears_vf_on_borrow() {
    // VY - VX = 0x03 - 0x0C borrows -> wraps to 0xF7, VF = 0.
    let m = run_arith_op(0x8017, 0x0C, 0x03);
    assert_eq!(m.v(0), 0xF7, "8XY7 result must wrap when borrowing");
    assert_eq!(
        m.v(15),
        0x00,
        "8XY7 must clear VF when the subtraction borrows"
    );
}

#[test]
fn op_8xy4_advances_pc_past_three_instructions() {
    let m = run_arith_op(0x8014, 0x00, 0x00);
    assert_eq!(m.pc(), ROM_BASE + 6, "PC advanced past the 3 instructions");
}
