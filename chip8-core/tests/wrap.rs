// Draw wrap quirk tests — expected values per the wrap behaviour documented in
// Cowgod's CHIP-8 technical reference / Timendus quirk quiz: with the wrap
// quirk, sprites wrap around screen edges (x wraps at 64, y wraps at 32);
// without it, they clip at the edges.

use chip8_core::Emulator;

/// Build an emulator with a sprite at `i_addr` and pc at a D5An opcode using
/// V[5]/V[A] as coordinates.
fn wrap_emu(sprite: &[u8], i_addr: u16, vx: u8, vy: u8, n: u8, wrap: bool) -> Emulator {
    let mut emu = Emulator::new();
    emu.memory[i_addr as usize..i_addr as usize + sprite.len()].copy_from_slice(sprite);
    emu.i = i_addr;
    emu.v[0x5] = vx;
    emu.v[0xA] = vy;
    let op = 0xD5A0u16 | n as u16;
    emu.load_rom(&op.to_be_bytes()).unwrap();
    emu.quirks.wrap = wrap;
    emu
}

fn lit(emu: &Emulator, x: u16, y: u16) -> bool {
    emu.display[y as usize * 64 + x as usize]
}

fn count_lit(emu: &Emulator) -> usize {
    emu.display.iter().filter(|p| **p).count()
}

#[test]
fn draw_wraps_columns_at_right_edge() {
    // Vx=62, sprite 0xF0 (11110000): cols 62,63 fit; the remaining two bits
    // wrap to columns 0,1.
    let mut emu = wrap_emu(&[0xF0], 0x0300, 62, 10, 1, true);
    emu.step();
    assert!(lit(&emu, 62, 10) && lit(&emu, 63, 10)); // right edge
    assert!(lit(&emu, 0, 10) && lit(&emu, 1, 10)); // wrapped to left edge
    assert!(!lit(&emu, 2, 10));
    assert_eq!(count_lit(&emu), 4); // exactly the 4 lit bits, none lost
    assert_eq!(emu.v[0xF], 0);
}

#[test]
fn draw_wraps_rows_at_bottom_edge() {
    // Vy=30, 3 rows of font glyph '2' (0xF0,0x10,0xF0): rows 30,31 fit;
    // row 32 wraps to y=0. 0x10 = 00010000 -> col 3 of vx=5 -> x=8.
    let mut emu = wrap_emu(&[0xF0, 0x10, 0xF0], 0x0300, 5, 30, 3, true);
    emu.step();
    assert!(lit(&emu, 5, 30) && lit(&emu, 6, 30) && lit(&emu, 7, 30) && lit(&emu, 8, 30));
    assert!(lit(&emu, 8, 31)); // row 0x10 at y=31: only col 8
    assert!(!lit(&emu, 5, 31) && !lit(&emu, 6, 31) && !lit(&emu, 7, 31));
    assert!(lit(&emu, 5, 0) && lit(&emu, 6, 0) && lit(&emu, 7, 0) && lit(&emu, 8, 0)); // wrapped row
    assert_eq!(count_lit(&emu), 9); // 4 + 1 + 4
    assert_eq!(emu.v[0xF], 0);
}

#[test]
fn draw_collision_wraps_too() {
    // Same wrapped draw twice: every pixel flips 1->0 -> VF=1 per Cowgod.
    let mut emu = wrap_emu(&[0xF0], 0x0300, 62, 10, 1, true);
    emu.step();
    assert_eq!(emu.v[0xF], 0);
    emu.memory[emu.pc as usize] = 0xD5;
    emu.memory[(emu.pc + 1) as usize] = 0xA1;
    emu.step();
    assert_eq!(emu.v[0xF], 1);
    assert_eq!(count_lit(&emu), 0); // XOR-ed back off, wrapped pixels included
}

#[test]
fn draw_clips_without_wrap_quirk() {
    // Same setup as draw_wraps_columns_at_right_edge with wrap off: the pixels
    // past col 63 must NOT appear; only 2 columns fit.
    let mut emu = wrap_emu(&[0xF0], 0x0300, 62, 10, 1, false);
    emu.step();
    assert!(lit(&emu, 62, 10) && lit(&emu, 63, 10));
    assert!(!lit(&emu, 0, 10) && !lit(&emu, 1, 10)); // no wrap
    assert_eq!(count_lit(&emu), 2);
}
