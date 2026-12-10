//! WS-WIRE2 gate tests: `Machine::frame()` must wire the CPU into the frame
//! loop — one frame executes the provisional cycles-per-frame budget of
//! opcodes, not just counters.
//!
//! Expected values come from real references, not from our own reasoning:
//! - `roms/2-ibm-logo.ch8` (Timendus suite, GPL-3.0) begins with `00 E0`
//!   (verified with `od -A x -t x1`: `00 e0 a2 2a ...`; the loop ref
//!   `2-ibm-logo.8o` lists `clear # Address 512 / 0x200`), and `00E0` is the
//!   documented "clears the screen" opcode.
//! - The provisional budget 10 cycles/frame (~600 IPS at 60 Hz, GOAL target
//!   ~500-700 IPS) is tuned in B2/D6; the exact-PC test below encodes it as
//!   `ROM_BASE + 2 * 10 = 0x214` so it compiles against pre-change code.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

const ROM_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/2-ibm-logo.ch8");

/// The first instruction of the real ibm-logo ROM is `00E0` (clear screen),
/// so one `frame()` on it must blank a pre-set pixel — proof the CPU ran.
#[test]
fn frame_executes_opcodes_from_a_real_rom() {
    let rom = std::fs::read(ROM_PATH).expect("roms/2-ibm-logo.ch8 must exist");
    assert_eq!(
        &rom[..2],
        [0x00, 0xE0],
        "reference ROM must start with 00E0"
    );
    let mut m = Machine::new(&rom, Quirks::default());
    m.set_pixel(0, 0, true);
    m.frame();
    assert!(
        !m.screen()[0][0],
        "frame() must execute the ROM's first opcode (00E0 clears the screen)"
    );
}

/// A frame of nops must advance PC by exactly the provisional budget
/// (10 instructions -> 0x214). Pre-change code leaves PC at ROM_BASE.
#[test]
fn frame_runs_the_provisional_cycles_per_frame_budget() {
    let rom = [0x00u8; 64]; // 32 nops; the budget never runs past the ROM
    let mut m = Machine::new(&rom, Quirks::default());
    m.frame();
    assert_eq!(
        m.pc(),
        ROM_BASE + 2 * 10,
        "one frame must execute the provisional budget of 10 instructions"
    );
}

/// Wiring the CPU must not drop the existing tick/frame bookkeeping.
#[test]
fn frame_still_counts_ticks_and_frames() {
    let mut m = Machine::new(&[0x00, 0x00], Quirks::default());
    m.frame();
    m.frame();
    assert_eq!(m.ticks(), 2);
    assert_eq!(m.frames(), 2);
}
