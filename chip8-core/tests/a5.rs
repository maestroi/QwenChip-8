//! A5a gate tests: the 16-char 0–F font (5 bytes each, 80 bytes total) at
//! the documented base 0x050, range 0x050–0x09F (SCHIP/COSMAC VIP history:
//! the font lives below the ROM base 0x200 and must not disturb the ROM).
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
