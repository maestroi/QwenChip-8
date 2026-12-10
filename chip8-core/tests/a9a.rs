//! A9a gate tests: the I-register I/O opcodes `FX1E` (I += VX) and
//! `FX29` (I := address of the font character VX names).
//!
//! Expected behaviour from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! "FX1E: the index register I will get the value in VX added to it" —
//! the original VIP did NOT set VF on overflow; "FX29: the index
//! register I is set to the address of the hexadecimal character in VX",
//! and the VIP "took the last nibble of VX and used that as the
//! character"). The 0–F font (5 bytes/glyph) is written at 0x050, so
//! the character address is 0x050 + (VX & 0x0F) * 5.
//! Ground truth from the committed corax+ ROM: it runs `A589 / 6604 /
//! F61E` (I = 0x589, V6 = 4, I += 4 → 0x58D — the same value it later
//! loads with `A58D` directly) and `6E08 / FE29` (VE = 8 → I = 0x078,
//! then FX65 reads the glyph bytes from there). Against the old nops:
//! I never changes, so the I asserts fail with the stale value.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// The documented font base: the 80-byte 0–F font (5 bytes/glyph) is
/// written at 0x050 (machine.rs); character c starts at 0x050 + c * 5.
const FONT_BASE: u16 = 0x050;

/// Run a ROM made of fixed 2-byte opcodes; returns the machine.
fn run_rom(rom: &[u8], cycles: u32) -> Machine {
    let mut m = Machine::new(rom, Quirks::default());
    m.run_cycles(cycles);
    m
}

// --- FX1E: I += VX --------------------------------------------------------

#[test]
fn op_fx1e_adds_vx_to_i() {
    // The corax+ sequence: I = 0x589, V6 = 4, FX1E (x=6) → I = 0x58D.
    // The ROM itself later sets I = 0x58D directly, so the two are
    // equivalent there. Old nop: I stays 0x589 → left: 1417 right: 1421.
    let m = run_rom(&[0xA5, 0x89, 0x66, 0x04, 0xF6, 0x1E], 3);
    assert_eq!(m.i(), 0x58D, "FX1E must add VX into I");
}

#[test]
fn op_fx1e_uses_the_x_nibble() {
    // I = 0xFF, V3 = 0x11, FX1E (x=3) → I = 0x110. A bug that used
    // V0 instead (unset, 0) leaves I at 0xFF.
    let m = run_rom(&[0xA0, 0xFF, 0x63, 0x11, 0xF3, 0x1E], 3);
    assert_eq!(m.i(), 0x110, "FX1E must use the register named by X");
}

#[test]
fn op_fx1e_is_16_bit_and_leaves_vf() {
    // I = 0xFFF + 0xFF = 0x10FE: I is a 16-bit register, it is NOT
    // clipped to the 12-bit addressing range (a 12-bit mask would give
    // 0x0FE; the old nop leaves 0xFFF). The guide: "unlike other
    // arithmetic instructions, this did not affect VF on overflow on
    // the original COSMAC VIP" — VF stays 0. (True u16 overflow needs
    // I > 0xFFFF, unreachable from ANNN+one FX1E, so the wrap choice
    // in cpu.rs is documented, not asserted here.)
    let m = run_rom(&[0xAF, 0xFF, 0x60, 0xFF, 0xF0, 0x1E], 3);
    assert_eq!(m.i(), 0x10FE, "FX1E must add into a 16-bit I");
    assert_eq!(
        m.v(0xF),
        0x00,
        "FX1E must not set VF on overflow (VIP default)"
    );
}

#[test]
fn op_fx1e_does_not_modify_vx() {
    let m = run_rom(&[0xA5, 0x89, 0x66, 0x04, 0xF6, 0x1E], 3);
    assert_eq!(m.v(6), 0x04, "FX1E must not modify VX itself");
}

// --- FX29: I := font character address ------------------------------------

#[test]
fn op_fx29_points_at_glyph_zero() {
    // V0 = 0 → I = 0x050 (the '0' glyph). Old nop: I = 0.
    let m = run_rom(&[0x60, 0x00, 0xF0, 0x29], 2);
    assert_eq!(m.i(), FONT_BASE, "FX29 must point I at the font glyph");
}

#[test]
fn op_fx29_glyph_eight_matches_corax_usage() {
    // corax+ runs `6E08 / FE29`: VE = 8 → I = 0x050 + 8 * 5 = 0x078,
    // then FX65 reads the glyph bytes from there. Old nop: I = 0.
    let m = run_rom(&[0x6E, 0x08, 0xFE, 0x29], 2);
    assert_eq!(
        m.i(),
        FONT_BASE + 8 * 5,
        "FX29 must scale the character by 5 bytes per glyph"
    );
}

#[test]
fn op_fx29_uses_the_low_nibble() {
    // The guide's documented VIP behaviour: "took the last nibble of VX
    // and used that as the character". V2 = 0x1A → glyph 0xA →
    // I = 0x050 + 10 * 5 = 0x082. A full-byte implementation would give
    // 0x050 + 26 * 5 = 0x0D2. Old nop: I = 0.
    let m = run_rom(&[0x62, 0x1A, 0xF2, 0x29], 2);
    assert_eq!(
        m.i(),
        FONT_BASE + 0xA * 5,
        "FX29 must use the low nibble of VX"
    );
}

#[test]
fn op_fx29_does_not_modify_vx() {
    let m = run_rom(&[0x6E, 0x08, 0xFE, 0x29], 2);
    assert_eq!(m.v(14), 0x08, "FX29 must not modify VX itself");
}

#[test]
fn op_fx29_advances_pc() {
    let m = run_rom(&[0xF0, 0x29], 1);
    assert_eq!(
        m.pc(),
        ROM_BASE + 2,
        "FX29 is a normal instruction: PC advances by 2"
    );
}
