//! Opcode tests for chip8-core.
//!
//! Expected values come from references, not from the implementation:
//! - CHIP-8 opcode semantics as documented (skip, add-with-carry, DRW XOR
//!   collision, timers, FX0A wait, call/return);
//! - the standard CHIP-8 fontset glyphs (digit '0' = F0 90 90 90 F0 — the
//!   canonical fontset every CHIP-8 reference documents);
//! - ROMs are plain code loaded at 0x200 (see NOTES.md evidence).

use chip8_core::{Chip8, RomError, ROM_START};

fn chip8(code: &[u8]) -> Chip8 {
    Chip8::new(code).expect("test ROM loads")
}

fn run(c: &mut Chip8, n: usize) {
    for _ in 0..n {
        c.step().expect("step succeeds");
    }
}

/// LD V0,0 / FX29 / LD V2,0 / LD V3,0 / DRW V2,V3,5 / JP self — font digit 0.
const FONT_ZERO_ROM: [u8; 12] = [
    0x60, 0x00, // LD V0, 0   (digit 0)
    0xF0, 0x29, // LD I, font(V0)
    0x62, 0x00, // LD V2, 0   (x)
    0x63, 0x00, // LD V3, 0   (y)
    0xD2, 0x35, // DRW V2, V3, 5
    0x12, 0x0A, // JP self (0x20A)
];

/// The documented fontset glyph for digit '0': rows F0 90 90 90 F0.
#[test]
fn fx29_font_digit_zero_matches_documented_fontset() {
    let mut c = chip8(&FONT_ZERO_ROM);
    run(&mut c, 5);
    // Row 0: 0xF0 = 11110000 -> x0..3 on, x4..7 off.
    for x in 0..4 {
        assert!(c.screen()[0][x], "row0 x{x} should be on (0xF0 bit)");
    }
    for x in 4..8 {
        assert!(!c.screen()[0][x], "row0 x{x} should be off");
    }
    // Row 1: 0x90 = 10010000 -> x0 and x3 on.
    assert!(c.screen()[1][0] && c.screen()[1][3], "row1: 0x90 bits");
    assert!(!c.screen()[1][1] && !c.screen()[1][2], "row1 gaps");
    // Row 4 == row 0 (0xF0 again).
    assert_eq!(c.screen()[0], c.screen()[4]);
}

/// CLS clears the display (documented: "Sets all pixels to off").
#[test]
fn cls_clears_display() {
    // LD I,0x20C / LD V0,1 / LD V1,1 / DRW V0,V1,1 / CLS / JP self / sprite F0
    let rom: [u8; 13] = [
        0xA2, 0x0C, // LD I, 0x20C
        0x60, 0x01, // LD V0, 1 (x)
        0x61, 0x01, // LD V1, 1 (y)
        0xD0, 0x11, // DRW V0, V1, 1
        0x00, 0xE0, // CLS
        0x12, 0x0A, // JP self
        0xF0, // sprite byte at 0x20C
    ];
    let mut c = chip8(&rom);
    run(&mut c, 4);
    assert!(c.screen()[1][1], "sprite pixel drawn before CLS");
    run(&mut c, 1); // CLS
    assert_eq!(c.screen(), &[[false; 64]; 32], "CLS must clear every pixel");
}

/// 6XNN loads an immediate; 7XNN adds without touching VF (documented).
#[test]
fn ld_and_add_immediate() {
    let rom: [u8; 8] = [0x60, 0x42, 0x70, 0x0F, 0x6F, 0x0A, 0x12, 0x06];
    let mut c = chip8(&rom);
    run(&mut c, 1);
    assert_eq!(c.regs()[0], 0x42, "LD V0,0x42");
    run(&mut c, 1);
    assert_eq!(c.regs()[0], 0x51, "ADD V0,0x0F: 0x42+0x0F");
    assert_eq!(c.regs()[15], 0x00, "7XNN does not set VF");
    run(&mut c, 1);
    assert_eq!(c.regs()[15], 0x0A, "LD VF,0x0A");
    run(&mut c, 1); // JP 0x206 self: state unchanged
    assert_eq!(c.regs()[0], 0x51, "JP self keeps state");
}

/// 3XNN skips when equal (documented). LD V0,5 / SE V0,5 / ADD V0,1 / self
#[test]
fn se_vx_nn_skips_when_equal() {
    let rom: [u8; 8] = [0x60, 0x05, 0x30, 0x05, 0x70, 0x01, 0x12, 0x06];
    let mut c = chip8(&rom);
    run(&mut c, 1);
    assert_eq!(c.pc(), ROM_START + 2);
    run(&mut c, 1); // SE equal -> skip the ADD
    assert_eq!(c.pc(), ROM_START + 6, "SE skipped the next instruction");
    assert_eq!(c.regs()[0], 5, "ADD was skipped");
}

/// 4XNN skips when not equal. LD V0,5 / SNE V0,6 / JP self / ADD V0,1
#[test]
fn sne_vx_nn_skips_when_unequal() {
    let rom: [u8; 8] = [0x60, 0x05, 0x40, 0x06, 0x12, 0x06, 0x70, 0x01];
    let mut c = chip8(&rom);
    run(&mut c, 2); // LD, SNE(5!=6 -> skip the JP)
    assert_eq!(c.pc(), ROM_START + 6, "SNE skipped the JP");
    run(&mut c, 1); // ADD V0,1
    assert_eq!(c.regs()[0], 6);
}

/// 8XY4 sets VF=1 on carry (documented: overflow -> VF=1).
#[test]
fn add_vx_vy_sets_carry() {
    let rom: [u8; 8] = [0x60, 0xFF, 0x61, 0x01, 0x80, 0x14, 0x12, 0x06];
    let mut c = chip8(&rom);
    run(&mut c, 3);
    assert_eq!(c.regs()[0], 0x00, "0xFF + 1 wraps");
    assert_eq!(c.regs()[15], 0x01, "carry flag set");
}

/// 8XY5 sets VF=0 on borrow (documented: underflow -> VF=0).
#[test]
fn sub_vx_vy_sets_borrow() {
    let rom: [u8; 8] = [0x60, 0x01, 0x61, 0x02, 0x80, 0x15, 0x12, 0x06];
    let mut c = chip8(&rom);
    run(&mut c, 3);
    assert_eq!(c.regs()[0], 0xFF, "1 - 2 wraps");
    assert_eq!(c.regs()[15], 0x00, "no borrow flag");
}

/// DRW XORs the sprite and sets VF=1 on collision; drawing twice erases.
#[test]
fn drw_xor_collision() {
    // LD I,0x20C / LD V0,2 / LD V1,3 / DRW / DRW / JP self / sprite F0
    let rom: [u8; 13] = [
        0xA2, 0x0C, // LD I, 0x20C
        0x60, 0x02, // LD V0, 2 (x)
        0x61, 0x03, // LD V1, 3 (y)
        0xD0, 0x11, // DRW V0, V1, 1
        0xD0, 0x11, // DRW again -> collision, XOR erases
        0x12, 0x0A, // JP self
        0xF0, // sprite at 0x20C
    ];
    let mut c = chip8(&rom);
    run(&mut c, 4);
    assert_eq!(c.regs()[15], 0x00, "first draw: no collision");
    assert!(c.screen()[3][2], "sprite pixel drawn at (2,3)");
    run(&mut c, 1); // second draw: XOR erases, VF=1
    assert!(!c.screen()[3][2], "XOR erased the pixel");
    assert_eq!(c.regs()[15], 0x01, "collision flag set");
}

/// FX15/FX07/FX18: delay and sound timers (documented semantics).
#[test]
fn timers_set_and_read() {
    let rom: [u8; 12] = [
        0x60, 0x20, // LD V0, 0x20
        0xF0, 0x15, // LD DT, V0
        0xF0, 0x07, // LD V0, DT
        0x61, 0x05, // LD V1, 5
        0xF1, 0x18, // LD ST, V1
        0x12, 0x0A, // JP self
    ];
    let mut c = chip8(&rom);
    run(&mut c, 3);
    assert_eq!(c.delay_timer(), 0x20, "delay timer set by FX15");
    assert_eq!(c.regs()[0], 0x20, "FX07 read the delay timer back");
    run(&mut c, 1); // LD V1, 5
    run(&mut c, 1); // LD ST, V1
    assert_eq!(c.sound_timer(), 0x05, "sound timer set by FX18");
}

/// FX0A waits while no key is pressed, then stores the key (documented).
#[test]
fn fx0a_waits_for_key() {
    // FX0A / ADD V0,1 / JP 0x202 (loops back onto the ADD once a key lands)
    let rom: [u8; 6] = [0xF0, 0x0A, 0x70, 0x01, 0x12, 0x02];
    let mut c = chip8(&rom);
    c.step().unwrap(); // no key pressed
    assert_eq!(c.pc(), ROM_START, "FX0A waits while no key is pressed");
    c.set_key(3, true);
    c.step().unwrap();
    assert_eq!(c.regs()[0], 3, "FX0A stored the pressed key");
    assert_eq!(c.pc(), ROM_START + 2, "FX0A completed");
}

/// EX9E skips when the key is pressed (documented).
#[test]
fn skp_skips_when_key_pressed() {
    // SKP V0 / ADD V0,1 / JP 0x200
    let rom: [u8; 6] = [0xE0, 0x9E, 0x70, 0x01, 0x12, 0x00];
    let mut c = chip8(&rom);
    run(&mut c, 1); // key up -> no skip
    assert_eq!(c.pc(), ROM_START + 2, "no skip while key up");
    c.set_key(0, true);
    run(&mut c, 1); // key down -> skip the ADD
    assert_eq!(c.pc(), ROM_START + 4, "SKP skipped the next instruction");
}

/// 1NNN-family: 2NNN calls, 00EE returns (documented).
#[test]
fn call_and_return() {
    // 0x200: CALL 0x206 / 0x202: ADD V0,1 / 0x204: JP 0x204 / 0x206: LD V1,5 / 0x208: RET
    let rom: [u8; 10] = [0x22, 0x06, 0x70, 0x01, 0x12, 0x04, 0x61, 0x05, 0x00, 0xEE];
    let mut c = chip8(&rom);
    run(&mut c, 1);
    assert_eq!(c.pc(), ROM_START + 6, "CALL jumped to the subroutine");
    run(&mut c, 1);
    assert_eq!(c.regs()[1], 5, "subroutine ran");
    run(&mut c, 1); // RET
    assert_eq!(c.pc(), ROM_START + 2, "RET returned to the caller");
    run(&mut c, 1); // ADD V0,1
    assert_eq!(c.regs()[0], 1);
}

/// Unknown opcodes and PC-out-of-range are RomError::Invalid, never a panic.
#[test]
fn invalid_opcodes_error() {
    let mut c = chip8(&[0x00, 0xFF]); // 0x00FF: not plain CHIP-8
    assert_eq!(c.step(), Err(RomError::Invalid));
    let mut c2 = chip8(&[0x12, 0x02]); // JP 0x202: beyond the 2-byte ROM -> zeros
    c2.step().unwrap();
    assert_eq!(c2.pc(), ROM_START + 2);
    assert_eq!(c2.step(), Err(RomError::Invalid), "PC ran into zero memory");
}

/// Empty ROM is TooShort; both errors Display as one line.
#[test]
fn rom_errors_display() {
    assert_eq!(Chip8::new(&[]).err(), Some(RomError::TooShort));
    for err in [RomError::TooShort, RomError::Invalid] {
        let msg = err.to_string();
        assert!(!msg.contains('\n'), "Display must be one line");
        assert!(!msg.is_empty());
    }
}
