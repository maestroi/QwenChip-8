//! Ground-truth tests for the thin chip8-core state slice:
//! `memory.rs` (4 KB RAM, fontset at 0x050, ROM at 0x200), `screen.rs`
//! (64x32 framebuffer) and `quirks.rs` (the ARCHITECTURE.md fields).
//!
//! Expected values come from documented CHIP-8 facts, not from our own code:
//! - 4 KiB (0x1000) address space, programs start at 0x200 — Wikipedia
//!   "CHIP-8" (Memory section) and Cowgod's Chip-8 Technical Reference.
//! - Fontset: 16 glyphs of 5 bytes at 0x050, the standard documented 4x5
//!   pixel font (Timendus suite FX29 baseline, README "Fx29").
//! - Screen: 64x32 monochrome (Wikipedia "CHIP-8", Graphics and sound).
use chip8_core::memory::{Memory, MemoryError, FONTSET_ADDRESS, RAM_SIZE, ROM_ADDRESS};
use chip8_core::quirks::Quirks;
use chip8_core::screen::{Screen, HEIGHT, WIDTH};

/// The standard CHIP-8 fontset: glyphs '0'..'F', 5 bytes each, MSB = leftmost
/// pixel. Documented value (Cowgod's Chip-8 Technical Reference; identical in
/// every CHIP-8 reference, incl. the 4x5 font note on Wikipedia).
const FONTSET: [[u8; 5]; 16] = [
    [0xF0, 0x90, 0x90, 0x90, 0xF0], // 0
    [0x20, 0x60, 0x20, 0x20, 0x70], // 1
    [0xF0, 0x10, 0xF0, 0x80, 0xF0], // 2
    [0xF0, 0x10, 0xF0, 0x10, 0xF0], // 3
    [0x90, 0x90, 0xF0, 0x10, 0x10], // 4
    [0xF0, 0x80, 0xF0, 0x10, 0xF0], // 5
    [0xF0, 0x80, 0xF0, 0x90, 0xF0], // 6
    [0xF0, 0x10, 0x20, 0x40, 0x40], // 7
    [0xF0, 0x90, 0xF0, 0x90, 0xF0], // 8
    [0xF0, 0x90, 0xF0, 0x10, 0xF0], // 9
    [0xF0, 0x90, 0xF0, 0x90, 0x90], // A
    [0xE0, 0x90, 0xE0, 0x90, 0xE0], // B
    [0xF0, 0x80, 0x80, 0x80, 0xF0], // C
    [0xE0, 0x90, 0x90, 0x90, 0xE0], // D
    [0xF0, 0x80, 0xF0, 0x80, 0xF0], // E
    [0xF0, 0x80, 0xF0, 0x80, 0x80], // F
];

#[test]
fn ram_is_4096_bytes_and_starts_zeroed() {
    let mem = Memory::new();
    assert_eq!(RAM_SIZE, 4096);
    // Outside the fontset, fresh RAM reads 0.
    for addr in [0x000_u16, 0x04F, 0x0A4, 0x1FF, 0x200, 0xFFF] {
        assert_eq!(mem.read(addr), 0, "addr {:#05x} should start zeroed", addr);
    }
    // write/read round-trip inside RAM.
    let mut mem = mem;
    mem.write(0x123, 0xAB);
    assert_eq!(mem.read(0x123), 0xAB);
}

#[test]
fn fontset_is_loaded_at_0x050() {
    let mem = Memory::new();
    assert_eq!(FONTSET_ADDRESS, 0x050);
    for (digit, glyph) in FONTSET.iter().enumerate() {
        let base = FONTSET_ADDRESS + digit as u16 * 5;
        for (row, byte) in glyph.iter().enumerate() {
            assert_eq!(
                mem.read(base + row as u16),
                *byte,
                "fontset glyph {digit:#X} row {row} at {base:#05x}"
            );
        }
    }
    // The fontset ends at 0x050 + 80 - 1 = 0x09F; 0x0A0 must still be zero.
    assert_eq!(mem.read(0x0A0), 0);
}

#[test]
fn rom_is_loaded_at_0x200() {
    let mut mem = Memory::new();
    assert_eq!(ROM_ADDRESS, 0x200);
    let rom = [0x00u8, 0xE0, 0x12, 0x34, 0xFF];
    mem.load_rom(&rom).expect("5-byte ROM must load");
    assert_eq!(mem.read(0x200), 0x00);
    assert_eq!(mem.read(0x201), 0xE0);
    assert_eq!(mem.read(0x202), 0x12);
    assert_eq!(mem.read(0x203), 0x34);
    assert_eq!(mem.read(0x204), 0xFF);
    // Nothing outside [0x200, 0x205) was touched.
    assert_eq!(mem.read(0x1FF), 0);
    assert_eq!(mem.read(0x205), 0);
    // The fontset survived the ROM load.
    assert_eq!(mem.read(FONTSET_ADDRESS), FONTSET[0][0]);
}

#[test]
fn rom_exactly_fillable_space_is_accepted() {
    let mut mem = Memory::new();
    // 0x200..=0xFFF is 3584 bytes; a ROM that size fits exactly.
    let rom = vec![0x42u8; RAM_SIZE - ROM_ADDRESS as usize];
    assert!(mem.load_rom(&rom).is_ok());
    assert_eq!(mem.read(0xFFF), 0x42);
}

#[test]
fn oversize_rom_is_rejected_and_ram_untouched() {
    let mut mem = Memory::new();
    let rom = vec![0x42u8; RAM_SIZE - ROM_ADDRESS as usize + 1]; // one byte too many
    let err = mem
        .load_rom(&rom)
        .expect_err("oversize ROM must be rejected");
    assert_eq!(err, MemoryError::RomTooLarge(rom.len()));
    assert_eq!(mem.read(0x200), 0, "rejected load must not write RAM");
}

#[test]
fn screen_is_64x32_and_set_reads_back() {
    let mut screen = Screen::new();
    assert_eq!((WIDTH, HEIGHT), (64, 32));
    assert!(!screen.pixel(0, 0));
    screen.set(3, 7);
    assert!(screen.pixel(3, 7));
    assert!(!screen.pixel(2, 7));
    assert!(!screen.pixel(4, 7));
    assert!(!screen.pixel(3, 6));
    assert!(!screen.pixel(3, 8));
}

#[test]
fn clear_blanks_all_2048_pixels() {
    let mut screen = Screen::new();
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            screen.set(x as u8, y as u8);
        }
    }
    screen.clear();
    let mut lit = 0;
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            if screen.pixel(x as u8, y as u8) {
                lit += 1;
            }
        }
    }
    assert_eq!(lit, 0, "clear() must blank every pixel");
}

#[test]
fn out_of_range_access_is_safe_noop() {
    let mut screen = Screen::new();
    screen.set(WIDTH as u8, 0); // x == 64: off-screen, must not panic
    screen.set(0, HEIGHT as u8); // y == 32: off-screen, must not panic
    assert!(!screen.pixel(WIDTH as u8, 0));
    assert!(!screen.pixel(0, HEIGHT as u8));
    screen.set(63, 31); // last in-range pixel still works
    assert!(screen.pixel(63, 31));
}

#[test]
fn quirks_has_the_architecture_fields_all_default_off() {
    // ARCHITECTURE.md: Quirks { shift, load_store_inc, jump_offset, vf_reset,
    // wrap }. Thin slice: fields exist and default to off (legacy behaviour);
    // test_suite_defaults() lands with the Phase 1 quirks increment.
    let q = Quirks::default();
    assert!(!q.shift);
    assert!(!q.load_store_inc);
    assert!(!q.jump_offset);
    assert!(!q.vf_reset);
    assert!(!q.wrap);
}
