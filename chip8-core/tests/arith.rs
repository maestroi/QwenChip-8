// Increment 2.2: 8xy4 — Vx += Vy with carry into VF.
// Cowgod CHIP-8 reference: "set VX equal to VX plus VY, set VF = carry.
// Carry is set to 1 if VX + VY > 255, otherwise 0." (8-bit wrap on the sum.)
// 7xKK already has its tests in add_imm.rs; VF carry is 8xy4's distinguishing bit.
use chip8_core::Emulator;

#[test]
fn add_8xy4_adds_vy_to_vx_no_carry() {
    let mut emu = Emulator::new();
    emu.v[0] = 0x10;
    emu.v[1] = 0x20;
    emu.v[0xF] = 0x00;
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x14; // 8014: V0 += V1 (0x10 + 0x20 = 0x30, no carry)
    emu.step();
    assert_eq!(emu.v[0], 0x30, "8xy4 must add Vy to Vx");
    assert_eq!(
        emu.v[0xF], 0x00,
        "8xy4 must clear VF when there is no carry"
    );
}

#[test]
fn add_8xy4_sets_vf_on_carry() {
    let mut emu = Emulator::new();
    emu.v[0] = 0xFF;
    emu.v[1] = 0x01;
    emu.v[0xF] = 0x00;
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x14; // 8014: V0 += V1 -> 0x00 with carry
    emu.step();
    assert_eq!(emu.v[0], 0x00, "8xy4 must wrap the sum modulo 256");
    assert_eq!(
        emu.v[0xF], 0x01,
        "8xy4 must set VF=1 when Vx+Vy overflows 8 bits"
    );
}

#[test]
fn add_8xy4_vf_as_operand_is_overwritten_by_carry() {
    let mut emu = Emulator::new();
    emu.v[4] = 0x80;
    emu.v[0xF] = 0x80; // y = F: VF is the operand here
    emu.memory[0x200] = 0x84;
    emu.memory[0x201] = 0xF4; // 84F4: V4 += VF -> 0x100, carry
    emu.step();
    assert_eq!(emu.v[4], 0x00, "8xy4 must add the operand register to Vx");
    assert_eq!(emu.v[0xF], 0x01, "VF ends as the carry flag, not the sum");
}

#[test]
fn add_8xy4_advances_pc_by_two() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x14;
    emu.step();
    assert_eq!(emu.pc, 0x202, "8xy4 must advance pc by 2");
}

#[test]
fn add_8xy_unknown_low_nibble_ignored() {
    let mut emu = Emulator::new();
    emu.v[0] = 0x05;
    emu.v[1] = 0x07;
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x18; // 8018: nibble 8 does not exist in CHIP-8, must be ignored
    emu.step();
    assert_eq!(emu.v[0], 0x05, "unknown 8xy8 must not change state");
    assert_eq!(emu.pc, 0x202, "unknown 8xy* opcodes still advance pc by 2");
}
