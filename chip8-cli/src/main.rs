//! chip8-cli — the emulator's binary crate (TUI + headless frame mode).
//!
//! Gate prerequisite 1 (WS1b): minimal main that prints `chip8-cli <version>`,
//! proving the crate builds and links against chip8-core. The headless path
//! (WS5) and TUI (WS6) land in later increments.

fn main() {
    println!("chip8-cli {}", env!("CARGO_PKG_VERSION"));
}
