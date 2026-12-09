// Increment 1.7: control flow — 1NNN jump, 2NNN call, 00EE return.
// Expected values from references: Cowgod CHIP-8 technical reference:
// 1NNN sets PC = NNN; 2NNN pushes PC (already advanced past the call) then
// sets PC = NNN; 00EE pops the stack into PC.
use chip8_core::Emulator;

#[test]
fn jump_1nnn_sets_pc_to_nnn() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0x12;
    emu.memory[0x201] = 0x34;
    emu.step();
    assert_eq!(emu.pc, 0x234, "1NNN must set pc = NNN");
}

#[test]
fn call_2nnn_pushes_return_address_and_jumps() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0x23;
    emu.memory[0x201] = 0x00;
    emu.step();
    assert_eq!(emu.pc, 0x300, "2NNN must set pc = NNN");
    assert_eq!(emu.sp, 1, "2NNN must push one stack entry");
    assert_eq!(
        emu.stack[0], 0x202,
        "call must push the next instruction's address"
    );
}

#[test]
fn return_00ee_pops_pc_from_stack() {
    let mut emu = Emulator::new();
    // Call at 0x200 -> 0x300, then 00EE at 0x300 returns to 0x202.
    emu.memory[0x200] = 0x23;
    emu.memory[0x201] = 0x00;
    emu.memory[0x300] = 0x00;
    emu.memory[0x301] = 0xEE;
    emu.step(); // call: pc = 0x300, stack[0] = 0x202
    emu.step(); // return: pc = stack[0], sp back to 0
    assert_eq!(emu.pc, 0x202, "00EE must pop the return address into pc");
    assert_eq!(emu.sp, 0, "00EE must pop the stack");
}
