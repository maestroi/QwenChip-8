// Increment 1.13 prerequisite: 7xKK — Vx += KK (Cowgod CHIP-8 reference:
// "set VX equal to VX plus KK"; 8-bit wrap; VF untouched). This is the
// opcode roms/2-ibm-logo.ch8 needs to space its six sprite draws (7009/7008/7004).
use chip8_core::Emulator;

#[test]
fn add_7xkk_adds_kk_to_vx() {
    let mut emu = Emulator::new();
    emu.v[0] = 0x0C; // IBM logo starts V0 at 12
    emu.memory[0x200] = 0x70;
    emu.memory[0x201] = 0x09; // 7009: V0 += 9
    emu.step();
    assert_eq!(emu.v[0], 0x15, "7xKK must add KK to Vx (0x0C + 9 = 0x15)");
}

#[test]
fn add_7xkk_wraps_at_8_bits() {
    let mut emu = Emulator::new();
    emu.v[3] = 0xFF;
    emu.memory[0x200] = 0x73;
    emu.memory[0x201] = 0x02; // 7302: V3 += 2 -> 0x01
    emu.step();
    assert_eq!(emu.v[3], 0x01, "7xKK must wrap modulo 256");
}

#[test]
fn add_7xkk_leaves_vf_untouched() {
    let mut emu = Emulator::new();
    emu.v[1] = 0x01;
    emu.v[0xF] = 0x5A;
    emu.memory[0x200] = 0x71;
    emu.memory[0x201] = 0x05; // 7105: V1 += 5; VF must not change
    emu.step();
    assert_eq!(emu.v[1], 0x06, "7xKK must add KK to Vx");
    assert_eq!(emu.v[0xF], 0x5A, "7xKK must not touch VF");
}
