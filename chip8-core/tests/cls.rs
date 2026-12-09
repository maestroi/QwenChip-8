// Increment 1.6: CLS (opcode 00E0) clears the display — Cowgod CHIP-8 spec.
use chip8_core::Emulator;

#[test]
fn clear_display_empties_every_pixel() {
    let mut emu = Emulator::new();
    emu.display[0] = true; // first pixel
    emu.display[33] = true; // interior pixel
    emu.display[64 * 32 - 1] = true; // last pixel
    assert!(
        emu.display.iter().any(|&p| p),
        "precondition: display not blank"
    );
    emu.clear_display();
    assert!(
        !emu.display.iter().any(|&p| p),
        "CLS must blank all 64*32 pixels"
    );
}
