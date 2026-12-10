//! 2.4a: 8xy6 SHR with the vf_reset quirk (Cowgod semantics:
//! Vx >>= 1; VF = old LSB, or 0 when quirks.shift_vf_reset).

use chip8_core::{Emulator, Quirks};

/// Emulator with 8xy6 (x=0, y=1) at 0x200 and V0 preset.
fn shr_emu(v0: u8, quirks: Quirks) -> Emulator {
    let mut emu = Emulator::new();
    emu.quirks = quirks;
    emu.v[0] = v0;
    emu.v[1] = 0xFF;
    emu.load_rom(&[0x80, 0x16]).unwrap();
    emu
}

/// VF-semantics pin: since d-5c the default has shift_vy_into_vx ON (Vx =
/// Vy>>1), so these shift_vf_reset tests must pin it off explicitly.
fn vf_quirks(shift_vf_reset: bool) -> Quirks {
    Quirks {
        shift_vf_reset,
        shift_vy_into_vx: false,
        ..Quirks::default()
    }
}

#[test]
fn shr_keeps_lsb_in_vf_when_quirk_off() {
    let mut emu = shr_emu(0x05, vf_quirks(false));
    emu.step();
    assert_eq!(emu.v[0], 0x02); // 0b0101 >> 1
    assert_eq!(emu.v[0xF], 1); // old LSB preserved (COSMAC VIP default)
    assert_eq!(emu.pc, 0x202);
}

#[test]
fn shr_clears_vf_when_quirk_on() {
    let mut emu = shr_emu(0x05, vf_quirks(true));
    emu.step();
    assert_eq!(emu.v[0], 0x02);
    assert_eq!(emu.v[0xF], 0); // VF cleared, not the old LSB
    assert_eq!(emu.pc, 0x202);
}

#[test]
fn shr_only_bit_shifts_to_zero() {
    let mut emu = shr_emu(0x01, vf_quirks(false));
    emu.step();
    assert_eq!(emu.v[0], 0x00);
    assert_eq!(emu.v[0xF], 1);
}

#[test]
fn shr_odd_lsb_still_shifts() {
    // 0x03 >> 1 = 0x01, old LSB 1 -> VF = 1 (quirk off).
    let mut emu = shr_emu(0x03, vf_quirks(false));
    emu.step();
    assert_eq!(emu.v[0], 0x01);
    assert_eq!(emu.v[0xF], 1);
}
