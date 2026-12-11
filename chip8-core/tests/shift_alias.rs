//! 8XY6/8XYE with X == 15: the VF write aliases the shifted register.
//!
//! Expected values come from the reference, not from this implementation:
//! the Timendus flags test (roms/4-flags.ch8) does `vF := 61; vF >>= vF;
//! v3 := vF` and then checks `v3 == 1` — and that checkmark PASSES on the
//! reference pass screen (.git/openloop-ref/flags.png, the suite's picture:
//! every result sprite on it is flag-ok). So after `8FF6` with v15 = 61 the
//! reference emulator leaves v15 = 1 (the bit shifted out), not 30: the flag
//! write lands on v15 after the shift (the test's own source comment: "should
//! be overwritten by flag"). The no-LSB group checks `v3 == 0` after
//! `vF := 60; vF >>= vF` (also passing on the reference), and the 8XYE group
//! mirrors this (v15 = 188 -> 1, v15 = 50 -> 0). The X = 2 groups check
//! `v2 == 30` and `VF == 1` after `v2 := 61; v2 >>= v2` — plain classic shift.

use chip8_core::Chip8;

fn after(code: &[u8], steps: usize) -> [u8; 16] {
    let mut c = Chip8::new(code).expect("test ROM loads");
    for _ in 0..steps {
        c.step().expect("step succeeds");
    }
    *c.regs()
}

/// `vF := 61; 8FF6` — the flags test's WITH-LSB group (reference: v3 = v15
/// == 1 passes, so v15 == 1; VF is v15 itself).
#[test]
fn shr_vf_vf_61_leaves_lsb_in_v15() {
    let regs = after(&[0x6F, 0x3D, 0x8F, 0xF6], 2); // LD V15,61 / 8FF6
    assert_eq!(
        regs[15], 1,
        "8FF6 with v15=61: the flag bit (1) overwrites v15"
    );
}

/// `vF := 60; 8FF6` — the flags test's no-LSB group (reference: v3 = v15
/// == 0 passes).
#[test]
fn shr_vf_vf_60_leaves_zero_in_v15() {
    let regs = after(&[0x6F, 0x3C, 0x8F, 0xF6], 2); // LD V15,60 / 8FF6
    assert_eq!(
        regs[15], 0,
        "8FF6 with v15=60: the flag bit (0) overwrites v15"
    );
}

/// `vF := 188; 8FFE` — the flags test's WITH-MSB group (reference: v3 == 1).
#[test]
fn shl_vf_vf_188_leaves_msb_in_v15() {
    let regs = after(&[0x6F, 0xBC, 0x8F, 0xFE], 2); // LD V15,188 / 8FFE
    assert_eq!(
        regs[15], 1,
        "8FFE with v15=188: the flag bit (1) overwrites v15"
    );
}

/// `vF := 50; 8FFE` — the flags test's no-MSB group (reference: v3 == 0).
#[test]
fn shl_vf_vf_50_leaves_zero_in_v15() {
    let regs = after(&[0x6F, 0x32, 0x8F, 0xFE], 2); // LD V15,50 / 8FFE
    assert_eq!(
        regs[15], 0,
        "8FFE with v15=50: the flag bit (0) overwrites v15"
    );
}

/// `v2 := 61; 8226` — X = 2, no aliasing: the classic shift (reference:
/// the X=2 groups check `v2 == 30` and `VF == 1`, both passing).
#[test]
fn shr_v2_v2_61_is_the_classic_shift() {
    let regs = after(&[0x62, 0x3D, 0x82, 0x26], 2); // LD V2,61 / 8226
    assert_eq!(regs[2], 30, "8226 with v2=61: v2 = 61 >> 1 = 30");
    assert_eq!(
        regs[15], 1,
        "8226 with v2=61: VF = LSB of the original v2 = 1"
    );
}
