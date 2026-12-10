//! A6c gate tests: `8XY6` (shift right) and `8XYE` (shift left) with VF flags.
//!
//! Expected values from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! modern CHIP-48/SUPER-CHIP default — shift VX in place, ignoring Y;
//! VF is set to the bit shifted out: the LSB for 8XY6, the MSB for 8XYE;
//! the original COSMAC VIP VX:=VY-then-shift variant is a quirk, not the
//! default).

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// V0=a, V1=b, then the shift op under test. VF starts at 0.
fn run_shift_op(op: u16, a: u8, b: u8) -> Machine {
    let rom = [0x60, a, 0x61, b, (op >> 8) as u8, (op & 0xFF) as u8];
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(3);
    m
}

#[test]
fn op_8xy6_shift_right_sets_vf_from_lsb() {
    // 0x0D >> 1 = 0x06; the shifted-out LSB was 1 -> VF = 1.
    let m = run_shift_op(0x8016, 0x0D, 0x00);
    assert_eq!(
        m.v(0),
        0x06,
        "8XY6 must set V0 = V0 >> 1 (0x0D >> 1 = 0x06)"
    );
    assert_eq!(
        m.v(15),
        0x01,
        "8XY6 must set VF to the bit shifted out (LSB of 0x0D is 1)"
    );
}

#[test]
fn op_8xy6_shift_right_clears_vf_when_lsb_is_zero() {
    // 0x0E >> 1 = 0x07; LSB was 0 -> VF = 0.
    let m = run_shift_op(0x8016, 0x0E, 0x00);
    assert_eq!(
        m.v(0),
        0x07,
        "8XY6 must set V0 = V0 >> 1 (0x0E >> 1 = 0x07)"
    );
    assert_eq!(
        m.v(15),
        0x00,
        "8XY6 must clear VF when the shifted-out LSB is 0"
    );
}

#[test]
fn op_8xy6_ignores_vy_in_default_mode() {
    // Default (modern) mode shifts VX in place: V1 = 0xFF must NOT leak
    // into V0 (the old COSMAC VIP variant would give 0x7F). 0x02 >> 1 = 0x01.
    let m = run_shift_op(0x8016, 0x02, 0xFF);
    assert_eq!(
        m.v(0),
        0x01,
        "8XY6 default must shift VX in place, ignoring VY (not the VIP variant 0xFF>>1)"
    );
    assert_eq!(m.v(1), 0xFF, "8XY6 must not affect VY");
    assert_eq!(m.v(15), 0x00, "8XY6 VF = shifted-out LSB of 0x02 is 0");
}

#[test]
fn op_8xye_shift_left_sets_vf_from_msb() {
    // 0x80 << 1 = 0x100 -> wraps to 0x00; shifted-out MSB was 1 -> VF = 1.
    let m = run_shift_op(0x801E, 0x80, 0x00);
    assert_eq!(
        m.v(0),
        0x00,
        "8XYE result must wrap when the MSB is shifted out"
    );
    assert_eq!(
        m.v(15),
        0x01,
        "8XYE must set VF to the bit shifted out (MSB of 0x80 is 1)"
    );
}

#[test]
fn op_8xye_shift_left_clears_vf_when_msb_is_zero() {
    // 0x40 << 1 = 0x80; MSB was 0 -> VF = 0.
    let m = run_shift_op(0x801E, 0x40, 0x00);
    assert_eq!(
        m.v(0),
        0x80,
        "8XYE must set V0 = V0 << 1 (0x40 << 1 = 0x80)"
    );
    assert_eq!(
        m.v(15),
        0x00,
        "8XYE must clear VF when the shifted-out MSB is 0"
    );
}

#[test]
fn op_8xy6_shifts_vf_itself_when_x_is_f() {
    // 8FF6 (x = F): VF = 0x03 >> 1 = 0x01, and VF (the shifted-out bit) = 1.
    let rom = [0x6F, 0x03, 0x8F, 0xF6];
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(2);
    assert_eq!(m.v(15), 0x01, "8FF6 must shift VF = 0x03 >> 1 = 0x01");
}

#[test]
fn op_8xy6_advances_pc_past_three_instructions() {
    let m = run_shift_op(0x8016, 0x00, 0x00);
    assert_eq!(m.pc(), ROM_BASE + 6, "PC advanced past the 3 instructions");
}
