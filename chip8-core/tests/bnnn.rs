//! 2.7: Bnnn jump with the jump_offset quirk (Cowgod/SCHIP semantics:
//! VIP jumps to NNN; SCHIP jumps to NNN + V0).

use chip8_core::{Emulator, Quirks};

/// Emulator with Bnnn (nnn = 0x200, x-nibble = 0) at 0x200 and V0 preset.
fn jump_emu(v0: u8, quirks: Quirks) -> Emulator {
    let mut emu = Emulator::new();
    emu.quirks = quirks;
    emu.v[0] = v0;
    emu.load_rom(&[0xB2, 0x00]).unwrap();
    emu
}

#[test]
fn bnnn_jumps_to_nnn_when_quirk_off() {
    let mut emu = jump_emu(0x10, Quirks::default());
    emu.step();
    assert_eq!(emu.pc, 0x200); // COSMAC VIP default: V0 ignored
}

#[test]
fn bnnn_jumps_to_nnn_plus_v0_when_quirk_on() {
    let mut emu = jump_emu(
        0x10,
        Quirks {
            jump_offset: true,
            ..Quirks::default()
        },
    );
    emu.step();
    assert_eq!(emu.pc, 0x210); // SCHIP: NNN + V0
}

#[test]
fn bnnn_offset_wraps_at_0xfff() {
    let mut emu = Emulator::new();
    emu.quirks = Quirks {
        jump_offset: true,
        ..Quirks::default()
    };
    emu.v[0] = 0x02;
    emu.load_rom(&[0xBF, 0xFF]).unwrap(); // NNN = 0xFFF
    emu.step();
    assert_eq!(emu.pc, 0x001); // (0xFFF + 2) wraps to 1
}
