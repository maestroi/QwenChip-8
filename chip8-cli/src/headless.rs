//! Headless run: execute N frames of a ROM and encode the final framebuffer
//! as a Netpbm P6 (binary) PPM stream (PLAN.md Phase 0a; ARCHITECTURE.md
//! assigns headless.rs "N frames → PPM P6").
//!
//! No file I/O happens here — [`run_headless`] takes the ROM bytes and
//! returns the PPM bytes; `main.rs` owns reading the ROM and writing the
//! screenshot file.

use chip8_core::emulator::Emulator;
use chip8_core::memory::MemoryError;
use chip8_core::quirks::Quirks;
use chip8_core::screen;

/// Documented Netpbm P6 header for a 64x32 image: magic, dimensions,
/// max value, newline (the Netpbm "format" specification).
pub const PPM_HEADER: &[u8] = b"P6\n64 32\n255\n";

/// Pixel payload size: WIDTH * HEIGHT * 3 bytes (one RGB triplet per pixel).
pub const SCREEN_BYTES: usize = screen::WIDTH * screen::HEIGHT * 3;

/// Instructions executed per frame — the fixed cycle budget (PLAN.md). A
/// design constant (~500 Hz is the documented CHIP-8 clock range; Phase 2
/// timers consume the cycles `step` returns).
pub const INSTRUCTIONS_PER_FRAME: u32 = 500;

/// Default frame count when `--frames` is not given.
pub const DEFAULT_FRAMES: u32 = 60;

/// Run `frames` frames of `rom` (each frame executes up to
/// [`INSTRUCTIONS_PER_FRAME`] instructions) and return the final screen as
/// a P6 PPM stream. Fails with [`MemoryError::RomTooLarge`] if the ROM does
/// not fit in RAM below 0x1000.
pub fn run_headless(rom: &[u8], frames: u32) -> Result<Vec<u8>, MemoryError> {
    let mut emu = Emulator::new(rom, Quirks::default())?;
    for _ in 0..frames {
        for _ in 0..INSTRUCTIONS_PER_FRAME {
            emu.step();
        }
    }
    Ok(encode_ppm(&emu))
}

/// Encode the emulator's framebuffer top-to-bottom as P6 RGB bytes.
fn encode_ppm(emu: &Emulator) -> Vec<u8> {
    let mut out = Vec::with_capacity(PPM_HEADER.len() + SCREEN_BYTES);
    out.extend_from_slice(PPM_HEADER);
    for y in 0..screen::HEIGHT {
        for x in 0..screen::WIDTH {
            let v = if emu.pixel(x as u8, y as u8) { 255 } else { 0 };
            out.extend_from_slice(&[v, v, v]);
        }
    }
    out
}
