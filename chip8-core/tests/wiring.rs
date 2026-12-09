// Increment 1.6a: fetch-decode-execute wiring (step/run_frame).
// Expected values from references: Cowgod CHIP-8 spec (00E0 = CLS, pc advances
// by 2 per instruction) and PLAN.md frame semantics (1 frame = OPS_PER_FRAME,
// start at 10).
use chip8_core::{Emulator, OPS_PER_FRAME};

#[test]
fn step_executes_cls_and_advances_pc() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0x00;
    emu.memory[0x201] = 0xE0;
    emu.display[0] = true; // precondition: something to clear
    emu.step();
    assert_eq!(emu.pc, 0x202, "pc must advance by 2 after one instruction");
    assert!(!emu.display[0], "00E0 must clear the display");
}

#[test]
fn step_ignores_unknown_opcode_without_panic() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0xD0; // DxyN: draw lands in 1.8, ignored for now
    emu.memory[0x201] = 0x00;
    emu.step();
    assert_eq!(emu.pc, 0x202);
    assert_eq!(
        emu.display,
        [false; 64 * 32],
        "unknown opcodes must not touch state"
    );
}

#[test]
fn pc_wraps_at_end_of_memory() {
    let mut emu = Emulator::new();
    emu.pc = 0xFFF;
    emu.step(); // fetches memory[0xFFF] then wrapped memory[0x000]
    assert_eq!(emu.pc, 0x0001, "pc must wrap past 0xFFF without panicking");
}

#[test]
fn run_frame_runs_ops_per_frame_instructions() {
    let mut emu = Emulator::new();
    assert_eq!(
        OPS_PER_FRAME, 10,
        "PLAN.md: 1 frame = 10 instructions to start"
    );
    emu.run_frame();
    assert_eq!(
        emu.pc as usize,
        0x200 + OPS_PER_FRAME * 2,
        "pc starts at 0x200 and advances 2 per op"
    );
}
