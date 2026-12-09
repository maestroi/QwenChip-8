// Increment 1.12 prerequisite (PLAN 2.6, partial): 6xKK register load and
// Annn set-I — without them the logo ROM renders blank frames. Expected values
// per Cowgod's CHIP-8 technical reference: 6xKK sets Vx = KK; Annn sets I =
// NNN. Test vectors 0x6101 / 0xA250 are the first instructions of
// roms/1-chip8-logo.ch8 (real reference, not invented).
use chip8_core::Emulator;

#[test]
fn set_vx_6xkk_loads_kk() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0x61;
    emu.memory[0x201] = 0x01;
    emu.step();
    assert_eq!(
        emu.v[1], 0x01,
        "6xKK must set Vx = KK (logo ROM: 6101 -> V1 = 01)"
    );
    assert_eq!(emu.v[0], 0, "6xKK must not touch other registers");
    assert_eq!(emu.pc, 0x202, "step must advance pc by 2");
}

#[test]
fn set_i_annn_loads_nnn() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0xA2;
    emu.memory[0x201] = 0x50;
    emu.step();
    assert_eq!(
        emu.i, 0x250,
        "Annn must set I = NNN (logo ROM: a250 -> I = 0x250)"
    );
    assert_eq!(emu.pc, 0x202, "step must advance pc by 2");
}

#[test]
fn set_vx_overwrites_previous_value() {
    let mut emu = Emulator::new();
    emu.v[3] = 0xAB;
    emu.memory[0x200] = 0x63;
    emu.memory[0x201] = 0x00;
    emu.step();
    assert_eq!(emu.v[3], 0x00, "6xKK with KK=0 must clear Vx");
}
