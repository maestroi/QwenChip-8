//! WS2 gate tests: Machine::new loads the ROM at the documented base, the
//! 64x32 screen starts blank, and the tick/frame counters start at zero.
//! Values are the documented CHIP-8 constants (ROM base 0x200, 64x32 screen).

use chip8_core::machine::{Machine, ROM_BASE, SCREEN_HEIGHT, SCREEN_WIDTH};
use chip8_core::quirks::Quirks;

#[test]
fn rom_is_loaded_at_documented_base() {
    let rom = [0x12, 0x34, 0x56];
    let m = Machine::new(&rom, Quirks::default());
    let base = ROM_BASE as usize;
    assert_eq!(
        &m.memory()[base..base + rom.len()],
        &[0x12u8, 0x34, 0x56],
        "ROM bytes must sit at the documented base 0x200"
    );
    // A5a: the only non-blank area below the ROM base is the font at
    // 0x050–0x09F (reference: Timendus guide); everything else stays blank.
    let blank_below = (0..base)
        .filter(|&a| !(0x050..0x0A0).contains(&a))
        .all(|a| m.memory()[a] == 0);
    assert!(
        blank_below,
        "memory below the ROM base stays blank except the font at 0x050"
    );
}

#[test]
fn screen_starts_blank_64x32() {
    let m = Machine::new(&[], Quirks::default());
    assert_eq!(m.screen().len(), SCREEN_HEIGHT, "screen height must be 32");
    assert!(
        m.screen()
            .iter()
            .all(|row| row.len() == SCREEN_WIDTH && row.iter().all(|&p| !p)),
        "every one of the 64x32 pixels must start off"
    );
}

#[test]
fn counters_start_at_zero_and_pc_at_rom_base() {
    let m = Machine::new(&[0x00, 0xE0], Quirks::default());
    assert_eq!(m.pc(), ROM_BASE, "PC starts at the ROM base");
    assert_eq!(m.ticks(), 0);
    assert_eq!(m.frames(), 0);
}
