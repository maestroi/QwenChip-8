// Increment 2.10a: memory op FX1E — I = I + Vx (Cowgod CHIP-8 reference).
// I is set directly in the test via Emulator.i; the result must stay within
// the 12-bit address space (masked & 0xFFF, per PLAN 2.10a).
use chip8_core::Emulator;

#[test]
fn fx1e_adds_vx_to_i() {
    let mut emu = Emulator::new();
    emu.i = 0x0200;
    emu.v[1] = 0x10;
    emu.memory[0x200] = 0xF1;
    emu.memory[0x201] = 0x1E; // F11E: I = I + V1
    emu.step();
    assert_eq!(emu.i, 0x0210, "FX1E must add Vx to I");
    assert_eq!(emu.pc, 0x202, "FX1E advances pc by 2");
}

#[test]
fn fx1e_uses_the_named_register() {
    let mut emu = Emulator::new();
    emu.i = 0x0300;
    emu.v[2] = 0x0F;
    emu.v[3] = 0xAA; // must not be read
    emu.memory[0x200] = 0xF2;
    emu.memory[0x201] = 0x1E; // F21E: I = I + V2
    emu.step();
    assert_eq!(
        emu.i, 0x030F,
        "FX1E must use Vx where x is the register nibble"
    );
}

#[test]
fn fx1e_masks_i_to_12_bits() {
    let mut emu = Emulator::new();
    emu.i = 0x0FFF;
    emu.v[0] = 0x01;
    emu.memory[0x200] = 0xF0;
    emu.memory[0x201] = 0x1E; // F01E: I = I + V0
    emu.step();
    assert_eq!(emu.i, 0x0000, "FX1E must mask I with 0xFFF");
}
