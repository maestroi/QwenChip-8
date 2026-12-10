//! B1 1/2: terminal byte -> CHIP-8 keypad mapping.
//! Expected values from the Timendus guide's QWERTY->VIP grid
//! (`1234`->`123C`, `QWER`->`456D`, `ASDF`->`789E`, `ZXCV`->`A0BF`);
//! br8kout paddles are 'a'->7 and 'd'->9 — measured headless on
//! roms/br8kout.ch8 (2026-12-10): key 7=left, 9=right (~1px/frame, wraps
//! edges; hex A/D do nothing, so `roms/LICENSES.md`'s "paddle: A and D"
//! describes the keyboard, not this ROM). Esc and all other bytes map to None.

use chip8_cli::tui::key_to_chip8;

#[test]
fn maps_qwerty_left_rows_to_vip_grid() {
    // digit row
    assert_eq!(key_to_chip8(b'1'), Some(1));
    assert_eq!(key_to_chip8(b'2'), Some(2));
    assert_eq!(key_to_chip8(b'3'), Some(3));
    assert_eq!(key_to_chip8(b'4'), Some(0xC));
    // QWER row
    assert_eq!(key_to_chip8(b'q'), Some(4));
    assert_eq!(key_to_chip8(b'w'), Some(5));
    assert_eq!(key_to_chip8(b'e'), Some(6));
    assert_eq!(key_to_chip8(b'r'), Some(0xD));
    // ASDF row — br8kout paddles: 'a'->7, 'd'->9
    assert_eq!(key_to_chip8(b'a'), Some(7));
    assert_eq!(key_to_chip8(b's'), Some(8));
    assert_eq!(key_to_chip8(b'd'), Some(9));
    assert_eq!(key_to_chip8(b'f'), Some(0xE));
    // ZXCV row
    assert_eq!(key_to_chip8(b'z'), Some(0xA));
    assert_eq!(key_to_chip8(b'x'), Some(0));
    assert_eq!(key_to_chip8(b'c'), Some(0xB));
    assert_eq!(key_to_chip8(b'v'), Some(0xF));
}

#[test]
fn non_grid_bytes_map_to_none() {
    assert_eq!(key_to_chip8(0x1B), None); // Esc stays reserved for exit
    assert_eq!(key_to_chip8(b'\r'), None);
    assert_eq!(key_to_chip8(b'5'), None); // 5-9/0 are off the grid
    assert_eq!(key_to_chip8(b'9'), None);
    assert_eq!(key_to_chip8(b'0'), None);
    assert_eq!(key_to_chip8(b'A'), None); // lowercase grid only
    assert_eq!(key_to_chip8(b'g'), None);
    assert_eq!(key_to_chip8(0x00), None);
}
