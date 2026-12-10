//! A4a gate tests: `DXYN` sprite draw, default behaviour (Group A, drawing).
//!
//! Semantics per the documented reference (Timendus "write-a-chip-8-emulator"
//! guide + the wiki opcode table in the loop cache): the sprite starts at
//! (Vx, Vy) with the start coordinates wrapping (&63/&31), each sprite byte is
//! XOR-ed into the video memory, the body clips at the screen edge (no
//! wrap_clip in this default), and VF=1 iff any pixel was cleared (collision),
//! else VF=0. Expected pixels come from the ROM's own sprite data
//! (`roms/2-ibm-logo.ch8` sprite 0 @ 0x22A = `ff 00 ff 00 3c ...` per the
//! upstream `.8o` trace: `sprite v0 v1 15` at v0=12, v1=8).

use chip8_core::machine::Machine;
use chip8_core::quirks::Quirks;

const IBM_LOGO: &[u8] = include_bytes!("../../roms/2-ibm-logo.ch8");

/// A ROM that sets V0=x, V1=y, I=0x20A (sprite data right after the code),
/// emits the draw TWICE (so a second `run_cycles` re-draws for the XOR
/// test) and appends `sprite.len()` rows of sprite bytes.
fn draw_rom(x: u8, y: u8, sprite: &[u8]) -> Vec<u8> {
    let draw = [0xD0u8, 0x10 | sprite.len() as u8];
    let mut rom = vec![0x60, x, 0x61, y, 0xA2, 0x0A];
    rom.extend_from_slice(&draw);
    rom.extend_from_slice(&draw);
    rom.extend_from_slice(sprite);
    rom
}

#[test]
fn ibm_logo_first_sprite_matches_rom_data_per_reference_trace() {
    // Reference trace (.8o): 00E0, A22A, 600C, 6108, D01F — sprite 15 rows
    // at V0=12, V1=8 from I=0x22A.
    let mut m = Machine::new(IBM_LOGO, Quirks::default());
    m.run_cycles(5);
    assert_eq!(m.v(0), 12);
    assert_eq!(m.v(1), 8);
    assert_eq!(m.v(15), 0, "first draw on a blank screen: no collision");
    for row in 0..15u16 {
        let byte = m.memory()[0x22A + row as usize];
        for bit in 0..8 {
            let lit = byte & (0x80 >> bit) != 0;
            assert_eq!(
                m.screen()[8 + row as usize][12 + bit as usize],
                lit,
                "sprite row {row} bit {bit} must match ROM byte {byte:#04x}"
            );
        }
    }
    assert!(
        m.screen()[23].iter().all(|&p| !p),
        "row 23 (one past the 15-row sprite at y=8) must stay blank"
    );
}

#[test]
fn op_dxyn_draws_sprite_rows_xor_and_vf0_on_blank_screen() {
    let rom = draw_rom(10, 5, &[0xFF, 0x00]);
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(4); // 600A, 6105, A206, D012
    for x in 10..18 {
        assert!(m.screen()[5][x], "row y=5, x={x}: 0xFF bit must be set");
    }
    assert!(
        !m.screen()[5][9] && !m.screen()[5][18],
        "outside the 8-pixel width"
    );
    assert!(!m.screen()[4][10], "row above must stay blank");
    assert!(
        m.screen()[6].iter().all(|&p| !p),
        "second sprite byte 0x00 draws nothing"
    );
    assert_eq!(m.v(15), 0, "no collision on a blank screen");
}

#[test]
fn op_dxyn_xor_clears_pixels_and_sets_vf1() {
    let rom = draw_rom(10, 5, &[0xFF]);
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(5); // second D012 XORs the same pixels back off
    assert!(
        m.screen()[5][10..18].iter().all(|&p| !p),
        "XOR of the same sprite clears the row"
    );
    assert_eq!(m.v(15), 1, "clearing pixels is a collision: VF=1");
}

#[test]
fn op_dxyn_vf1_when_sprite_overlaps_an_existing_pixel() {
    let rom = draw_rom(10, 5, &[0xFF]);
    let mut m = Machine::new(&rom, Quirks::default());
    m.set_pixel(12, 5, true); // one pixel the sprite will clear
    m.run_cycles(4);
    assert!(!m.screen()[5][12], "overlapping pixel is XOR-ed to 0");
    assert_eq!(m.v(15), 1, "any cleared pixel sets VF=1");
}

#[test]
fn op_dxyn_clips_at_the_screen_edge_by_default() {
    // V0=60: an 8-pixel-wide sprite starts at x=60, so only x=60..63 draw.
    let rom = draw_rom(60, 5, &[0xFF]);
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(4);
    for x in 60..64 {
        assert!(m.screen()[5][x], "x={x} inside the screen must draw");
    }
    assert!(!m.screen()[5][0], "clipped pixels must NOT wrap to x=0");
    assert_eq!(m.v(15), 0, "clipped-off pixels never collide");
}

#[test]
fn op_dxyn_start_coordinates_wrap() {
    // V0=65 wraps to x=1 (&63): the sprite draws at x=1..8.
    let rom = draw_rom(65, 5, &[0xFF]);
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(4);
    for x in 1..9 {
        assert!(m.screen()[5][x], "wrapped start x=1: pixel {x} must draw");
    }
    assert!(!m.screen()[5][0] && !m.screen()[5][9], "exactly x=1..8");
    assert_eq!(m.v(15), 0);
}
