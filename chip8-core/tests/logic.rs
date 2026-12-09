// Increment 2.3: 8xy1 OR, 8xy2 AND, 8xy3 XOR.
// Cowgod CHIP-8 reference (2.12a fix: 8xy1/8xy2 had been swapped, which the
// corax+/flags golden runs caught — both ROMs exercise these opcodes):
//   8XY1: set VX equal to VX OR VY.
//   8XY2: set VX equal to VX AND VY.
//   8XY3: set VX equal to VX XOR VY.
// Expected values from the Timendus 4-flags HAPPY rows (v3=15, vF=20).
use chip8_core::Emulator;

#[test]
fn or_8xy1_bitwise_or() {
    let mut emu = Emulator::new();
    emu.v[3] = 15;
    emu.v[0xF] = 20;
    emu.memory[0x200] = 0x83;
    emu.memory[0x201] = 0xF1; // 83F1: V3 = V3 | VF -> 31 (4-flags: v3 |= vF)
    emu.step();
    assert_eq!(emu.v[3], 31, "8xy1 must OR Vy into Vx");
}

#[test]
fn and_8xy2_bitwise_and() {
    let mut emu = Emulator::new();
    emu.v[3] = 15;
    emu.v[0xF] = 20;
    emu.memory[0x200] = 0x83;
    emu.memory[0x201] = 0xF2; // 83F2: V3 = V3 & VF -> 4 (4-flags: v3 &= vF)
    emu.step();
    assert_eq!(emu.v[3], 4, "8xy2 must AND Vy into Vx");
}

#[test]
fn xor_8xy3_bitwise_xor() {
    let mut emu = Emulator::new();
    emu.v[0] = 0x0C; // 1100
    emu.v[1] = 0x0A; // 1010
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x13; // 8013: V0 = V0 ^ V1 -> 0110
    emu.step();
    assert_eq!(emu.v[0], 0x06, "8xy3 must XOR Vy into Vx");
}

#[test]
fn logic_advances_pc_by_two() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x11;
    emu.step();
    assert_eq!(emu.pc, 0x202, "8xy1 must advance pc by 2");
}
