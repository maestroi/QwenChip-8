// DxyN draw tests — expected values per Cowgod's CHIP-8 technical reference:
// pixels are XOR-ed with the sprite at I; VF=1 iff any pixel flipped 1->0.

use chip8_core::Emulator;

/// Build an emulator with a sprite loaded at `i_addr` and pc at the DxyN opcode.
/// Coordinates go in V[5]/V[A]; the opcode below selects those registers.
fn draw_emu(sprite: &[u8], i_addr: u16, vx: u8, vy: u8, n: u8) -> Emulator {
    let mut emu = Emulator::new();
    emu.memory[i_addr as usize..i_addr as usize + sprite.len()].copy_from_slice(sprite);
    emu.i = i_addr;
    emu.v[0x5] = vx;
    emu.v[0xA] = vy;
    let op = 0xD5A0u16 | n as u16;
    emu.load_rom(&op.to_be_bytes()).unwrap();
    emu.quirks.wrap = false; // 1.8 clips; wrap mode lands in 1.9
    emu
}

fn lit(emu: &Emulator, x: u16, y: u16) -> bool {
    emu.display[y as usize * 64 + x as usize]
}

#[test]
fn draw_xor_sets_pixels_and_clears_vf() {
    // Glyph '0' from the standard fontset (Cowgod): 0xF0,0x90,0x90,0x90,0xF0
    let mut emu = draw_emu(&[0xF0, 0x90], 0x0300, 5, 10, 2);
    emu.step(); // D5A2: draw at (5,10), 2 rows
                // Row 0xF0 = 11110000: columns 5..8 lit on y=10
    assert!(lit(&emu, 5, 10) && lit(&emu, 6, 10) && lit(&emu, 7, 10) && lit(&emu, 8, 10));
    assert!(!lit(&emu, 9, 10));
    // Row 0x90 = 10010000: columns 5 and 8 lit on y=11
    assert!(lit(&emu, 5, 11) && lit(&emu, 8, 11));
    assert!(!lit(&emu, 6, 11) && !lit(&emu, 7, 11));
    // First draw on blank screen: no pixel flips 1->0, VF stays 0
    assert_eq!(emu.v[0xF], 0);
    assert_eq!(emu.pc, 0x202);
}

#[test]
fn draw_collision_sets_vf_and_xors_pixels_back() {
    let mut emu = draw_emu(&[0xF0], 0x0300, 5, 10, 1);
    emu.step(); // draw once: pixels set, pc = 0x202
    assert_eq!(emu.v[0xF], 0);
    // Re-place the same opcode where pc now points and step again.
    emu.memory[emu.pc as usize] = 0xD5;
    emu.memory[(emu.pc + 1) as usize] = 0xA1;
    emu.step(); // same sprite at same spot: all pixels flip 1->0
    assert_eq!(emu.v[0xF], 1); // collision per Cowgod
    assert!(!lit(&emu, 5, 10) && !lit(&emu, 6, 10)); // XOR-ed back off
}

#[test]
fn draw_partial_overlap_still_sets_vf() {
    // Sprite B overlaps sprite A on one lit pixel: that pixel flips 1->0 -> VF=1
    let mut emu = draw_emu(&[0xF0], 0x0300, 5, 10, 1);
    emu.step(); // A at (5,10): cols 5-8 lit
                // Second draw offset by 1: 0x70 = 01110000 at (6,10): cols 7-8 flip off, col 9 turns on
    emu.memory[emu.pc as usize] = 0xD6;
    emu.memory[(emu.pc + 1) as usize] = 0xA1;
    emu.v[6] = 6; // opcode 0xD6A1 selects V[6] for x
    emu.i = 0x0301;
    emu.memory[0x0301] = 0x70;
    emu.step();
    assert_eq!(emu.v[0xF], 1); // some pixel went 1->0
    assert!(lit(&emu, 5, 10) && lit(&emu, 6, 10)); // cols 5-6 untouched by B
    assert!(!lit(&emu, 7, 10) && !lit(&emu, 8, 10)); // cols 7-8 XOR-ed off
    assert!(lit(&emu, 9, 10)); // col 9 newly lit
}

#[test]
fn draw_clips_at_screen_edges() {
    // Vx=62 with an 8-wide sprite: only 2 columns fit (62,63); rest is clipped,
    // not wrapped (1.8 has no wrap). Vy=30 with 5 rows: only 2 rows fit.
    let mut emu = draw_emu(&[0xF0, 0x90, 0x90, 0x90, 0xF0], 0x0300, 62, 30, 5);
    emu.step();
    // Visible part: row y=30 cols 62,63 lit; y=31 col 62 lit; y=32+ clipped away.
    assert!(lit(&emu, 62, 30) && lit(&emu, 63, 30));
    assert!(lit(&emu, 62, 31));
    assert!(!lit(&emu, 63, 31));
    // Nothing wrapped to the top of the screen: row 0 must stay blank.
    for x in 0..64 {
        assert!(!lit(&emu, x, 0), "pixel wrapped to top row at x={x}");
    }
    assert_eq!(emu.v[0xF], 0);
}
