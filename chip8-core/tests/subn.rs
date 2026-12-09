// Increment 2.5: 8xy7 SUBN.
// Cowgod CHIP-8 reference:
//   8XY7: set VX = VY - VX; VF = 1 if no borrow (VY >= VX), 0 otherwise.
use chip8_core::Emulator;

#[test]
fn subn_no_borrow_sets_vf1() {
    let mut emu = Emulator::new();
    emu.v[0] = 5;
    emu.v[1] = 12;
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x17; // 8017: V0 = V1 - V0 -> 12 - 5 = 7, no borrow
    emu.step();
    assert_eq!(emu.v[0], 0x07, "8xy7 must set Vx = Vy - Vx");
    assert_eq!(
        emu.v[0xF], 0x01,
        "8xy7 must set VF=1 when Vy >= Vx (no borrow)"
    );
}

#[test]
fn subn_borrow_wraps_and_clears_vf() {
    let mut emu = Emulator::new();
    emu.v[0] = 0x0A;
    emu.v[1] = 0x03;
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x17; // 8017: V0 = 0x03 - 0x0A = 0xF9 (wrap), borrow
    emu.step();
    assert_eq!(emu.v[0], 0xF9, "8xy7 result wraps 8-bit on borrow");
    assert_eq!(emu.v[0xF], 0x00, "8xy7 must clear VF on borrow");
}

#[test]
fn subn_vf_as_operand_read_before_flag_overwrite() {
    let mut emu = Emulator::new();
    emu.v[1] = 5;
    emu.v[0xF] = 0xFF;
    emu.memory[0x200] = 0x81;
    emu.memory[0x201] = 0xF7; // 81F7: V1 = VF - V1 -> 0xFF - 5 = 0xFA
    emu.step();
    assert_eq!(
        emu.v[1], 0xFA,
        "operand VF must be read before the borrow flag overwrites it"
    );
    assert_eq!(emu.v[0xF], 0x01, "no borrow: 0xFF >= 5, VF=1");
}

#[test]
fn subn_advances_pc_by_two() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x17;
    emu.step();
    assert_eq!(emu.pc, 0x202, "8xy7 must advance pc by 2");
}
