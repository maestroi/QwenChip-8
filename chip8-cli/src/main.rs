//! chip8-cli — the only crate that does I/O (ARCHITECTURE.md).
//!
//! Scaffold placeholder: real flags (--frames/--screenshot/--input/--tui) and
//! the headless PPM writer arrive in later Phase 0a/Phase 1 increments.

fn main() {
    eprintln!(
        "usage: chip8-cli [--frames N] [--screenshot OUT.ppm] [--input KEYS.txt] [--tui] <rom.ch8>"
    );
    std::process::exit(1);
}
