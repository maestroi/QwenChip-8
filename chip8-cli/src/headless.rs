//! Headless frame mode (WS5): run N frames on a ROM and write a P3 PPM
//! screenshot of `Machine::screen()`. No terminal, no timing — deterministic.

use std::io::{self, Write};

use chip8_core::{Machine, Quirks};

/// Run `frames` frames on `rom` and write a P3 PPM (64x32, white-on-black)
/// to `out`. Pixels are `255` on, `0` off.
pub fn write_screenshot<W: Write>(rom: &[u8], frames: u32, out: &mut W) -> io::Result<()> {
    let mut machine = Machine::new(rom, Quirks::default());
    for _ in 0..frames {
        machine.frame();
    }
    writeln!(out, "P3")?;
    writeln!(out, "64 32")?;
    writeln!(out, "255")?;
    for row in machine.screen() {
        for (x, on) in row.iter().enumerate() {
            if x > 0 {
                out.write_all(b" ")?;
            }
            let v = if *on { "255" } else { "0" };
            write!(out, "{v} {v} {v}")?;
        }
        out.write_all(b"\n")?;
    }
    out.flush()
}
