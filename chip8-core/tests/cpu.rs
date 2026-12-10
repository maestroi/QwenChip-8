//! WS3 gate tests: `run_cycles` advances PC and executes `00E0` (clear) and
//! `0000` (nop). Hand-computed bytes: [0x00, 0xE0] is one clear instruction,
//! [0x00, 0x00] is one nop; each is 2 bytes at the ROM base 0x200.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

fn blank_screen(m: &Machine) -> bool {
    m.screen().iter().all(|row| row.iter().all(|&p| !p))
}

#[test]
fn clear_opcode_blanks_screen_and_advances_pc() {
    let mut m = Machine::new(&[0x00, 0xE0], Quirks::default());
    m.set_pixel(3, 5, true);
    assert!(m.screen()[5][3], "pixel set before the clear");
    m.run_cycles(1);
    assert!(blank_screen(&m), "00E0 must clear every pixel");
    assert_eq!(
        m.pc(),
        ROM_BASE + 2,
        "PC advances by the 2-byte instruction"
    );
}

#[test]
fn nop_advances_pc_and_leaves_screen_untouched() {
    let mut m = Machine::new(&[0x00, 0x00, 0x00, 0x00], Quirks::default());
    m.set_pixel(0, 0, true);
    m.run_cycles(2);
    assert_eq!(m.pc(), ROM_BASE + 4, "two nops advance PC by 4");
    assert!(m.screen()[0][0], "nop must not clear the screen");
    assert!(blank_screen(&Machine::new(&[], Quirks::default())));
}
