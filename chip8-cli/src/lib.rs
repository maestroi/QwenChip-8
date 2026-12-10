//! chip8-cli library target (B1 1/2): exposes the TUI and headless
//! drivers so integration tests in `chip8-cli/tests/` can call them;
//! the binary itself stays in `main.rs`.

pub mod headless;
pub mod tui;
