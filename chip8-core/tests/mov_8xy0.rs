// Increment 2.12a: 8xy0 register move.
// Cowgod CHIP-8 reference: 8XY0: set VX equal to VY.
// Root cause of corax+ 80/F5/F9/CX and 4-flags text+expect FAILs: the suite's
// drawCharacter/expect macros are all `v0 := REG`. Expected values from the
// Timendus suite (corax+ 8xy0 test, 4-flags `v5 := vF`).
use chip8_core::Emulator;

#[test]
fn mov_copies_vy_into_vx() {
    // corax+ 8xy0 test: v5 := 42; v7 := 0; v7 := v5 -> v7 = 42
    let mut emu = Emulator::new();
    emu.v[5] = 42;
    emu.memory[0x200] = 0x87;
    emu.memory[0x201] = 0x50; // 8750: V7 = V5
    emu.step();
    assert_eq!(emu.v[7], 42, "8xy0 must set Vx = Vy");
}

#[test]
fn mov_y_is_vf() {
    // 4-flags: `v5 := vF` after 8xy5 set VF=1 -> V5 = 1
    let mut emu = Emulator::new();
    emu.v[0xF] = 1;
    emu.memory[0x200] = 0x85;
    emu.memory[0x201] = 0xF0; // 85F0: V5 = VF
    emu.step();
    assert_eq!(emu.v[5], 1, "8xy0 must copy VF when y=F");
}

#[test]
fn mov_x_is_vf() {
    let mut emu = Emulator::new();
    emu.v[0] = 9;
    emu.memory[0x200] = 0x8F;
    emu.memory[0x201] = 0x00; // 8F00: VF = V0
    emu.step();
    assert_eq!(emu.v[0xF], 9, "8xy0 must write VF when x=F");
}

#[test]
fn mov_advances_pc_by_two() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0x87;
    emu.memory[0x201] = 0x50;
    emu.step();
    assert_eq!(emu.pc, 0x202, "8xy0 must advance pc by 2");
}
