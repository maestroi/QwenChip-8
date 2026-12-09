// Increment 1.5: standard 4x5 fontset (0..F) at 0x050..0x0A0.
// Expected bytes from the CHIP-8 spec (Cowgod "architectural overview" and the
// octo/chip8 font table used across implementations); MSB = top pixel row.

use chip8_core::Emulator;

#[test]
fn fontset_first_and_last_glyph() {
    let emu = Emulator::new();
    // Glyph '0' at 0x050.
    assert_eq!(&emu.memory[0x050..0x055], &[0xF0, 0x90, 0x90, 0x90, 0xF0]);
    // Glyph 'F' at 0x050 + 15*5 = 0x09B, last font byte at 0x09F.
    assert_eq!(&emu.memory[0x09B..0x0A0], &[0xF0, 0x80, 0xF0, 0x80, 0x80]);
    // Nothing written outside the font region.
    assert_eq!(emu.memory[0x04F], 0);
    assert_eq!(emu.memory[0x0A0], 0);
}

#[test]
fn fontset_all_glyphs_present() {
    let emu = Emulator::new();
    // Spot-check middles: '5' = F0 80 F0 10 F0, 'A' = F0 90 F0 90 90.
    assert_eq!(
        &emu.memory[0x050 + 5 * 5..0x050 + 6 * 5],
        &[0xF0, 0x80, 0xF0, 0x10, 0xF0]
    );
    assert_eq!(
        &emu.memory[0x050 + 10 * 5..0x050 + 11 * 5],
        &[0xF0, 0x90, 0xF0, 0x90, 0x90]
    );
    // Every font byte is non-zero (no glyph slot left blank).
    for byte in &emu.memory[0x050..0x0A0] {
        assert_ne!(*byte, 0);
    }
}
