//! A9b gate tests: the BCD opcode `FX33`.
//!
//! Expected behaviour from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! "FX33: Binary-coded decimal conversion — it takes the number in VX
//! ... and converts it to three decimal digits, storing these digits in
//! memory at the address in the index register I. For example, if VX
//! contains 156 ... it would put the number 1 at the address in I, 5 in
//! address I + 1, and 6 in address I + 2"). The digits are VX/100,
//! (VX/10)%10, VX%10. VF, I and the other registers are untouched
//! (this project's convention for FX arithmetic — the guide leaves the
//! VIP's VF result "undefined" for these).

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// Run a ROM made of fixed 2-byte opcodes; returns the machine.
fn run_rom(rom: &[u8], cycles: u32) -> Machine {
    let mut m = Machine::new(rom, Quirks::default());
    m.run_cycles(cycles);
    m
}

/// The three BCD bytes at memory[I], memory[I+1], memory[I+2].
fn bcd(m: &Machine, i: u16) -> [u8; 3] {
    [
        m.memory()[i as usize],
        m.memory()[i as usize + 1],
        m.memory()[i as usize + 2],
    ]
}

// --- The documented example: VX = 156 -> 1, 5, 6 --------------------------

#[test]
fn op_fx33_stores_the_documented_example() {
    // Guide's example verbatim: V0 = 156, I = 0x300, FX33 (x=0) ->
    // memory[0x300..0x303] = [1, 5, 6]. Against the old nop the bytes
    // stay 0 (ROM_BASE region is zeroed above 0x200+len(rom)).
    let m = run_rom(&[0xA3, 0x00, 0x60, 0x9C, 0xF0, 0x33], 3);
    assert_eq!(
        bcd(&m, 0x300),
        [1, 5, 6],
        "FX33 must store 156 as 1,5,6 at I"
    );
}

#[test]
fn op_fx33_uses_the_x_nibble() {
    // V2 = 255 -> 2,5,5 at I = 0x400. A bug that used V0 instead
    // (unset, 0) leaves the bytes at 0.
    let m = run_rom(&[0xA4, 0x00, 0x62, 0xFF, 0xF2, 0x33], 3);
    assert_eq!(
        bcd(&m, 0x400),
        [2, 5, 5],
        "FX33 must use the register named by X"
    );
    assert_eq!(m.v(0), 0, "FX33 must not write V0");
}

#[test]
fn op_fx33_handles_the_single_and_double_digits() {
    // V1 = 7 -> 0,0,7 (leading zeros are stored, not skipped).
    let m = run_rom(&[0xA3, 0x00, 0x61, 0x07, 0xF1, 0x33], 3);
    assert_eq!(bcd(&m, 0x300), [0, 0, 7], "FX33 must store 7 as 0,0,7");
    // V1 = 99 -> 0,9,9 (boundary just under 100).
    let m = run_rom(&[0xA3, 0x00, 0x61, 0x63, 0xF1, 0x33], 3);
    assert_eq!(bcd(&m, 0x300), [0, 9, 9], "FX33 must store 99 as 0,9,9");
}

#[test]
fn op_fx33_handles_the_three_digit_boundary() {
    // V1 = 100 -> 1,0,0; V1 = 255 (max u8) -> 2,5,5.
    let m = run_rom(&[0xA3, 0x00, 0x61, 0x64, 0xF1, 0x33], 3);
    assert_eq!(bcd(&m, 0x300), [1, 0, 0], "FX33 must store 100 as 1,0,0");
    let m = run_rom(&[0xA3, 0x00, 0x61, 0xFF, 0xF1, 0x33], 3);
    assert_eq!(bcd(&m, 0x300), [2, 5, 5], "FX33 must store 255 as 2,5,5");
}

// --- Guards: nothing else changes ------------------------------------------

#[test]
fn op_fx33_leaves_vx_i_and_vf_untouched() {
    // Pre-set V3 = 0xAB and VF = 0x77 via 6XNN/8XY0-style setup is not
    // needed: just check after FX33 that VX still holds 156, I is still
    // 0x300 and VF is still 0 (a wrong implementation that clobbers
    // them fails here even if the digits are right).
    let m = run_rom(&[0xA3, 0x00, 0x60, 0x9C, 0xF0, 0x33], 3);
    assert_eq!(m.v(0), 156, "FX33 must not modify VX");
    assert_eq!(m.i(), 0x300, "FX33 must not modify I");
    assert_eq!(m.v(0xF), 0, "FX33 must not modify VF");
    // The bytes ABOVE the three digits are untouched too.
    assert_eq!(m.memory()[0x303], 0, "FX33 must write exactly three bytes");
}

#[test]
fn op_fx33_advances_the_pc() {
    // Three instructions -> PC = ROM_BASE + 6.
    let m = run_rom(&[0xA3, 0x00, 0x60, 0x9C, 0xF0, 0x33], 3);
    assert_eq!(m.pc(), ROM_BASE + 6, "FX33 must advance the PC by 2");
}
