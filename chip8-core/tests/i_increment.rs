//! FX55/FX65 advance I by x+1 after the transfer (the Octo default; the
//! "leave I unchanged" reading is a quirk that is OFF).
//!
//! Ground truth: danm8ku.8o's title_screen steps its 80-byte DANM8KU bitmap
//! with `load v0` — roms/danm8ku.ch8 disassembles (verified 2026-12-11) to
//! `CLS / LD VA,56 / LD VB,11 / LD I,title / loop: DRW VA,VB,1 / F065 /
//! ADD VA,-8 / ... / SE VB,0x15 / JP loop` (0x2CA..0x2E2). With I left
//! unchanged the ROM redraws title[0] = 0x00 eighty times and the logo never
//! appears (ticket T1). The DRW after the FX55/FX65 below makes the advance
//! observable: with I advanced it reads marker bytes 0xAA/0x55 placed just
//! past the transferred block; with I unchanged it re-reads the block itself.

use chip8_core::Chip8;

fn chip8(code: &[u8]) -> Chip8 {
    Chip8::new(code).expect("test ROM loads")
}

/// Code at 0x200 plus marker bytes 0xAA 0x55 at file offsets 0x103/0x104
/// (addresses 0x303/0x304) — just past the three bytes an FX55/FX65 with
/// x=2 transfers at 0x300..0x302.
fn marker_rom(code: &[u8]) -> Vec<u8> {
    let mut rom = vec![0u8; 0x105];
    rom[..code.len()].copy_from_slice(code);
    rom[0x103] = 0xAA;
    rom[0x104] = 0x55;
    rom
}

/// FX55 x=2 stores v0..v2 at 0x300..0x302 and must leave I at 0x303; the
/// following DRW then draws the marker bytes, not the stored block.
#[test]
fn fx55_advances_i_by_x_plus_one() {
    let code = [
        0x60, 0x0F, // LD V0, 0x0F
        0x61, 0xF0, // LD V1, 0xF0
        0x62, 0xFF, // LD V2, 0xFF
        0xA3, 0x00, // LD I, 0x300
        0xF2, 0x55, // FX55 x=2: store v0..v2; I -> 0x303
        0x63, 0x0F, // LD V3, 15 (sprite x)
        0x64, 0x05, // LD V4, 5  (sprite y)
        0xD3, 0x42, // DRW V3, V4, 2
        0x12, 0x10, // JP self (0x210)
    ];
    let mut c = chip8(&marker_rom(&code));
    for _ in 0..8 {
        c.step().expect("step succeeds");
    }
    let s = c.screen();
    // I advanced: bytes 0xAA/0x55 drawn at rows 5/6 from x=15. With I left
    // unchanged the DRW would redraw the stored 0x0F/0xF0 instead — the
    // exact opposite pattern (0x0F lights row 5 at x19..22, not x15/17).
    assert!(
        s[5][15],
        "row 5 first pixel: 0xAA MSB is 1 (I advanced past the store)"
    );
    assert!(
        s[5][17],
        "row 5: 0xAA bit 5 is 1 (second lit pixel of 0xAA)"
    );
    assert!(
        !s[6][15],
        "row 6 first pixel: 0x55 MSB is 0 (0xF0 would light it)"
    );
    assert!(s[6][16], "row 6: 0x55 bit 6 is 1");
}

/// FX65 x=2 loads v0..v2 from 0x300..0x302 and must leave I at 0x303; the
/// following DRW then draws the marker bytes, not the loaded block.
#[test]
fn fx65_advances_i_by_x_plus_one() {
    let code = [
        0xA3, 0x00, // LD I, 0x300
        0xF2, 0x65, // FX65 x=2: v0..v2 = mem[0x300..0x302]; I -> 0x303
        0x63, 0x0F, // LD V3, 15 (sprite x)
        0x64, 0x05, // LD V4, 5  (sprite y)
        0xD3, 0x42, // DRW V3, V4, 2
        0x12, 0x0A, // JP self (0x20A)
    ];
    let mut rom = marker_rom(&code);
    // The block FX65 loads — and that the pre-fix DRW would redraw:
    rom[0x100] = 0x01;
    rom[0x101] = 0x02;
    rom[0x102] = 0x03;
    let mut c = chip8(&rom);
    for _ in 0..5 {
        c.step().expect("step succeeds");
    }
    let regs = c.regs();
    assert_eq!(
        (regs[0], regs[1], regs[2]),
        (1, 2, 3),
        "FX65 itself loaded the block from 0x300"
    );
    let s = c.screen();
    // I advanced: 0xAA/0x55 drawn. I unchanged would draw 0x01/0x02: row 5
    // would light only x=22 (0x01's LSB), not x=15.
    assert!(
        s[5][15],
        "row 5 first pixel: 0xAA MSB is 1 (I advanced past the load)"
    );
    assert!(
        !s[5][22],
        "row 5 last pixel: 0xAA LSB is 0 (0x01 would light it)"
    );
    assert!(s[6][16], "row 6: 0x55 bit 6 is 1 (0x02 would not)");
}
