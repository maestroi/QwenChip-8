// Increment 2.12a: 8xy5 SUB.
// Cowgod CHIP-8 reference:
//   8XY5: set VX = VX - VY; VF = 1 if no borrow (VX >= VY), 0 on borrow.
// Root cause of corax+ 85/VX and 4-flags 8xy5-row FAILs. Expected values from
// the Timendus suite (corax+ 8xy5 test, 4-flags HAPPY/CARRY rows).
use chip8_core::Emulator;

#[test]
fn sub_no_borrow_sets_vf1() {
    // 4-flags HAPPY: v3 := 20; vF := 15; v3 -= vF -> 5, no carry
    let mut emu = Emulator::new();
    emu.v[3] = 20;
    emu.v[0xF] = 15;
    emu.memory[0x200] = 0x83;
    emu.memory[0x201] = 0xF5; // 83F5: V3 = V3 - VF
    emu.step();
    assert_eq!(emu.v[3], 5, "8xy5 must set Vx = Vx - Vy");
    assert_eq!(
        emu.v[0xF], 1,
        "8xy5 must set VF=1 when Vx >= Vy (no borrow)"
    );
}

#[test]
fn sub_borrow_wraps_and_clears_vf() {
    // 4-flags CARRY: v2 := 95; v2 -= 100 -> 251 (wrap), borrow
    let mut emu = Emulator::new();
    emu.v[2] = 95;
    emu.v[1] = 100;
    emu.memory[0x200] = 0x82;
    emu.memory[0x201] = 0x15; // 8215: V2 = V2 - V1
    emu.step();
    assert_eq!(emu.v[2], 251, "8xy5 result wraps 8-bit on borrow");
    assert_eq!(emu.v[0xF], 0, "8xy5 must clear VF on borrow");
}

#[test]
fn sub_corax_values() {
    // corax+ 8xy5 test: v6 := 140; v7 := 120; v7 -= v6 -> 236, borrow
    let mut emu = Emulator::new();
    emu.v[7] = 120;
    emu.v[6] = 140;
    emu.memory[0x200] = 0x87;
    emu.memory[0x201] = 0x65; // 8765: V7 = V7 - V6
    emu.step();
    assert_eq!(emu.v[7], 236, "corax+ expects 120 - 140 = 236");
    assert_eq!(emu.v[0xF], 0, "corax+ 120 < 140 borrows -> VF=0");
}

#[test]
fn sub_same_register_no_borrow() {
    // 4-flags: v5 := 10; vF := 10; v5 -= vF -> 0, no carry (N - N)
    let mut emu = Emulator::new();
    emu.v[5] = 10;
    emu.v[0xF] = 10;
    emu.memory[0x200] = 0x85;
    emu.memory[0x201] = 0xF5; // 85F5: V5 = V5 - VF
    emu.step();
    assert_eq!(emu.v[5], 0, "N - N must be 0");
    assert_eq!(emu.v[0xF], 1, "N - N must not borrow -> VF=1");
}

#[test]
fn sub_reads_vf_before_overwrite() {
    // 4-flags: vF := 20; vF -= 15 -> result 5, but the flag overwrites VF:
    // the x==F operand must be read before VF is written.
    let mut emu = Emulator::new();
    emu.v[0xF] = 20;
    emu.v[1] = 15;
    emu.memory[0x200] = 0x8F;
    emu.memory[0x201] = 0x15; // 8F15: VF = VF - V1
    emu.step();
    assert_eq!(
        emu.v[0xF], 1,
        "VF must end as the no-borrow flag (20 >= 15)"
    );
}

#[test]
fn sub_advances_pc_by_two() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0x83;
    emu.memory[0x201] = 0xF5;
    emu.step();
    assert_eq!(emu.pc, 0x202, "8xy5 must advance pc by 2");
}
