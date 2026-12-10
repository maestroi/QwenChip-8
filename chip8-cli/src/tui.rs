//! WS6a TUI rendering: draw `Machine::screen()` as unicode half-block
//! lines to stdout, one frame per ~16 ms tick. Raw terminal mode, Esc
//! exit and terminal restore land in WS6b; this module only renders.

use std::io::{self, Write};
use std::thread::sleep;
use std::time::Duration;

use chip8_core::{Machine, Quirks};

/// Render one 64x32 framebuffer as 16 lines of 64 unicode half-block
/// characters. Each character covers two pixel rows (top, bottom):
/// `█` both lit, `▀` top only, `▄` bottom only, ` ` neither.
pub fn render(screen: &[[bool; 64]; 32]) -> String {
    let mut out = String::with_capacity(16 * 65);
    for pair in screen.chunks(2) {
        let (top, bottom) = (&pair[0], &pair[1]);
        for x in 0..64 {
            out.push(match (top[x], bottom[x]) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        out.push('\n');
    }
    out
}

/// Run the TUI: one `Machine::frame()` per tick (~16 ms), printing the
/// rendered screen each tick. Stops when stdout closes (piped reader
/// gone); Esc/raw-mode exit is WS6b.
pub fn run(rom: &[u8]) {
    let mut machine = Machine::new(rom, Quirks::default());
    let stdout = io::stdout();
    loop {
        machine.frame();
        let mut out = stdout.lock();
        if write!(out, "{}", render(machine.screen())).is_err() {
            return;
        }
        sleep(Duration::from_millis(16));
    }
}
