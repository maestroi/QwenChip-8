//! A5a/A5b gate tests: the 16-char 0–F font (5 bytes each, 80 bytes total) at
//! the documented base 0x050, range 0x050–0x09F (SCHIP/COSMAC VIP history:
//! the font lives below the ROM base 0x200 and must not disturb the ROM).
//! A5b additionally proves the font is drawable text: `A050` + `D005`
//! renders glyph '0' at the origin.
//!
//! Expected glyph bytes are the documented reference values (Timendus
//! "Write a Chip-8 emulator" guide, verified in the loop cache
//! `.git/openloop-ref/write-a-chip-8-emulator`):
//! 0=F0 90 90 90 F0; 1=20 60 20 20 70; 2=F0 10 F0 80 F0; 3=F0 10 F0 10 F0;
//! 4=90 90 F0 10 10; 5=F0 80 F0 10 F0; 6=F0 80 F0 90 F0; 7=F0 10 20 40 40;
//! 8=F0 90 F0 90 F0; 9=F0 90 F0 10 F0; A=F0 90 F0 90 90; B=E0 90 E0 90 E0;
//! C=F0 80 80 80 F0; D=E0 90 90 90 E0; E=F0 80 F0 80 F0; F=F0 80 F0 80 80.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

const FONT_BASE: usize = 0x050;

#[test]
fn font_glyph_zero_at_0x050_matches_reference() {
    let m = Machine::new(&[0x00], Quirks::default());
    assert_eq!(
        &m.memory()[FONT_BASE..FONT_BASE + 5],
        &[0xF0, 0x90, 0x90, 0x90, 0xF0],
        "glyph '0' at 0x050 must be the reference bytes F0 90 90 90 F0"
    );
}

#[test]
fn font_glyph_f_at_0x09b_matches_reference() {
    let m = Machine::new(&[0x00], Quirks::default());
    let f = FONT_BASE + 15 * 5; // 0x050 + 75 = 0x09B
    assert_eq!(f, 0x09B, "glyph 'F' must start at 0x050 + 15*5 = 0x09B");
    assert_eq!(
        &m.memory()[f..f + 5],
        &[0xF0, 0x80, 0xF0, 0x80, 0x80],
        "glyph 'F' at 0x09B must be the reference bytes F0 80 F0 80 80"
    );
}

#[test]
fn font_load_leaves_rom_at_0x200_untouched() {
    let rom = [0xDE, 0xAD, 0xBE, 0xEF];
    let m = Machine::new(&rom, Quirks::default());
    assert_eq!(
        &m.memory()[ROM_BASE as usize..ROM_BASE as usize + 4],
        &rom,
        "ROM bytes at 0x200 must be loaded verbatim"
    );
    // The font is exactly 80 bytes ending at 0x09F; nothing between 0x0A0
    // and the ROM base may be touched by the font load.
    assert!(
        m.memory()[0x0A0..ROM_BASE as usize].iter().all(|&b| b == 0),
        "reserved area above the font must stay blank"
    );
}

/// A5b: the A5a font is usable for text. ROM `A050 D005` (ANNN sets
/// I=0x050, then DXYN draws 5 rows from memory[I..] at (V0,V1)=(0,0) —
/// registers are zero on a fresh Machine). Expected pixels are the
/// reference glyph '0' bytes F0 90 90 90 F0 (Timendus guide, same source
/// as the asserts above), MSB-first per the documented sprite convention.
#[test]
fn font_glyph_zero_draws_at_origin_matches_reference() {
    let mut m = Machine::new(&[0xA0, 0x50, 0xD0, 0x05], Quirks::default());
    m.run_cycles(2);
    assert_eq!(m.i(), 0x050, "ANNN must set I to the font base 0x050");
    assert_eq!(m.v(15), 0, "first draw onto a blank screen: no collision");
    let glyph = [0xF0u8, 0x90, 0x90, 0x90, 0xF0];
    for (row, &byte) in glyph.iter().enumerate() {
        for bit in 0..8usize {
            let expected = byte & (0x80 >> bit) != 0;
            assert_eq!(
                m.screen()[row][bit],
                expected,
                "pixel (x={bit}, y={row}) must match glyph '0' byte {byte:#04X}"
            );
        }
    }
    // Exactly the glyph's 14 set bits (4+2+2+2+4) may be lit; everything
    // else on the 64x32 screen stays blank.
    let lit = m.screen().iter().flatten().filter(|&&p| p).count();
    assert_eq!(lit, 14, "only the 14 glyph '0' pixels may be lit");
}
