// Increment 2.10b: memory op FX29 — I = 0x050 + Vx * 5 (fontset sprite
// address, Cowgod CHIP-8 reference; font at 0x050..0x0A0, 5 bytes/glyph).
use chip8_core::Emulator;

#[test]
fn fx29_sets_i_to_font_sprite() {
    let mut emu = Emulator::new();
    emu.v[2] = 2;
    emu.memory[0x200] = 0xF2;
    emu.memory[0x201] = 0x29; // F229: I = font sprite for V2
    emu.step();
    assert_eq!(emu.i, 0x050 + 2 * 5, "FX29 must set I = 0x050 + Vx*5");
    assert_eq!(emu.pc, 0x202, "FX29 advances pc by 2");
}

#[test]
fn fx29_points_at_the_glyph_bytes() {
    let mut emu = Emulator::new();
    emu.v[0] = 2;
    emu.memory[0x200] = 0xF0;
    emu.memory[0x201] = 0x29;
    emu.step();
    // '2' glyph per the codebase fontset: [F0, 10, F0, 80, F0] (Cowgod).
    assert_eq!(
        &emu.memory[emu.i as usize..emu.i as usize + 5],
        &[0xF0, 0x10, 0xF0, 0x80, 0xF0],
        "I must address the 5-byte glyph for Vx"
    );
}

#[test]
fn fx29_uses_the_named_register() {
    let mut emu = Emulator::new();
    emu.v[1] = 0x0F; // must not be read
    emu.v[3] = 0;
    emu.memory[0x200] = 0xF3;
    emu.memory[0x201] = 0x29; // F329: I = font sprite for V3
    emu.step();
    assert_eq!(
        emu.i, 0x050,
        "FX29 must use Vx where x is the register nibble"
    );
}
