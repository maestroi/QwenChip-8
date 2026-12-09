// Increment 2.3: 8xy1 AND, 8xy2 OR, 8xy3 XOR.
// Cowgod CHIP-8 reference:
//   8XY1: set VX equal to VX AND VY.
//   8XY2: set VX equal to VX OR VY.
//   8XY3: set VX equal to VX XOR VY.
use chip8_core::Emulator;

#[test]
fn and_8xy1_bitwise_and() {
    let mut emu = Emulator::new();
    emu.v[0] = 0x0C; // 1100
    emu.v[1] = 0x0A; // 1010
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x11; // 8011: V0 = V0 & V1 -> 1000
    emu.step();
    assert_eq!(emu.v[0], 0x08, "8xy1 must AND Vy into Vx");
}

#[test]
fn or_8xy2_bitwise_or() {
    let mut emu = Emulator::new();
    emu.v[0] = 0x0C; // 1100
    emu.v[1] = 0x0A; // 1010
    emu.memory[0x200] = 0x80;
    emu.memory[0x201] = 0x12; // 8012: V0 = V0 | V1 -> 1110
    emu.step();
    assert_eq!(emu.v[0], 0x0E, "8xy2 must OR Vy into Vx");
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
