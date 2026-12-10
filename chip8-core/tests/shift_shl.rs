//! 2.4b: 8xyE SHL with the vf_reset quirk (Cowgod semantics:
//! Vx <<= 1; VF = old MSB, or 0 when quirks.shift_vf_reset).

use chip8_core::{Emulator, Quirks};

/// Emulator with 8xyE (x=0, y=1) at 0x200 and V0 preset.
fn shl_emu(v0: u8, quirks: Quirks) -> Emulator {
    let mut emu = Emulator::new();
    emu.quirks = quirks;
    emu.v[0] = v0;
    emu.v[1] = 0xFF;
    emu.load_rom(&[0x80, 0x1E]).unwrap();
    emu
}

/// VF-semantics pin: since d-5c the default has shift_vy_into_vx ON (Vx =
/// Vy<<1), so these shift_vf_reset tests must pin it off explicitly.
fn vf_quirks(shift_vf_reset: bool) -> Quirks {
    Quirks {
        shift_vf_reset,
        shift_vy_into_vx: false,
        ..Quirks::default()
    }
}

#[test]
fn shl_keeps_msb_in_vf_when_quirk_off() {
    let mut emu = shl_emu(0x85, vf_quirks(false));
    emu.step();
    assert_eq!(emu.v[0], 0x0A); // 0b1000_0101 << 1 = 0b1_0000_1010, bit 8 dropped
    assert_eq!(emu.v[0xF], 1); // old MSB preserved (COSMAC VIP default)
    assert_eq!(emu.pc, 0x202);
}

#[test]
fn shl_clears_vf_when_quirk_on() {
    let mut emu = shl_emu(0x85, vf_quirks(true));
    emu.step();
    assert_eq!(emu.v[0], 0x0A);
    assert_eq!(emu.v[0xF], 0); // VF cleared, not the old MSB
    assert_eq!(emu.pc, 0x202);
}

#[test]
fn shl_msb_clear_still_shifts() {
    // 0x41 << 1 = 0x82, old MSB 0 -> VF = 0 (quirk off).
    let mut emu = shl_emu(0x41, vf_quirks(false));
    emu.step();
    assert_eq!(emu.v[0], 0x82);
    assert_eq!(emu.v[0xF], 0);
}

#[test]
fn shl_only_bit_shifts_to_zero() {
    let mut emu = shl_emu(0x80, vf_quirks(false));
    emu.step();
    assert_eq!(emu.v[0], 0x00);
    assert_eq!(emu.v[0xF], 1);
}
