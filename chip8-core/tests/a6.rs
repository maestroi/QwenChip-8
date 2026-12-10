//! A6a gate tests: `8XY1` (OR), `8XY2` (AND), `8XY3` (XOR) — bitwise logic.
//!
//! Expected values from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! 8XY1 sets VX to the bitwise OR of VX and VY, 8XY2 to the AND, 8XY3 to
//! the XOR; VY is not affected in any case; the guide sets no flag for
//! these three, so VF is left unchanged — the documented default here).

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// V0=0x0C (1100), V1=0x03 (0011), then the 8XY op under test.
fn run_logic_op(op: u16) -> Machine {
    let rom = [0x60, 0x0C, 0x61, 0x03, (op >> 8) as u8, (op & 0xFF) as u8];
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(3);
    m
}

#[test]
fn op_8xy1_sets_vx_to_or_of_vx_and_vy() {
    // 0x0C | 0x03 = 0x0F; V1 untouched.
    let m = run_logic_op(0x8011);
    assert_eq!(
        m.v(0),
        0x0F,
        "8XY1 must set V0 = V0 OR V1 (0x0C|0x03 = 0x0F)"
    );
    assert_eq!(m.v(1), 0x03, "8XY1 must not affect VY");
    assert_eq!(m.pc(), ROM_BASE + 6, "PC advanced past the 3 instructions");
}

#[test]
fn op_8xy2_sets_vx_to_and_of_vx_and_vy() {
    // 0x0C & 0x03 = 0x00; V1 untouched.
    let m = run_logic_op(0x8012);
    assert_eq!(
        m.v(0),
        0x00,
        "8XY2 must set V0 = V0 AND V1 (0x0C&0x03 = 0x00)"
    );
    assert_eq!(m.v(1), 0x03, "8XY2 must not affect VY");
}

#[test]
fn op_8xy3_sets_vx_to_xor_of_vx_and_vy() {
    // 0x0C ^ 0x03 = 0x0F; V1 untouched.
    let m = run_logic_op(0x8013);
    assert_eq!(
        m.v(0),
        0x0F,
        "8XY3 must set V0 = V0 XOR V1 (0x0C^0x03 = 0x0F)"
    );
    assert_eq!(m.v(1), 0x03, "8XY3 must not affect VY");
}

#[test]
fn op_8xy1_and_xor_disjoint_bits_via_nibbles() {
    // Distinct x/y nibbles: V2=0b1010, V5=0b0110 -> OR=0b1110, AND=0b0010,
    // XOR=0b1100. Proves the x/y nibble decode, not just V0/V1.
    let cases = [(0x8251u16, 0x0Eu8), (0x8252, 0x02), (0x8253, 0x0C)];
    for (op, expected) in cases {
        let rom = [0x62, 0x0A, 0x65, 0x06, (op >> 8) as u8, (op & 0xFF) as u8];
        let mut m = Machine::new(&rom, Quirks::default());
        m.run_cycles(3);
        assert_eq!(
            m.v(2),
            expected,
            "op {op:#06x} must set V2 = V2 op V5 (0x0A op 0x06)"
        );
        assert_eq!(m.v(5), 0x06, "op {op:#06x} must not affect V5");
    }
}

#[test]
fn op_8xy_logic_does_not_touch_vf() {
    // VF preset to 5; the documented default leaves VF unchanged
    // (the Timendus guide sets no flag for 8XY1/2/3).
    let rom = [0x6F, 0x05, 0x60, 0x0C, 0x61, 0x03, 0x80, 0x11];
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(4);
    assert_eq!(
        m.v(0xF),
        0x05,
        "8XY1 must not change VF (documented default)"
    );
    assert_eq!(m.v(0), 0x0F, "8XY1 result still computed");
}
