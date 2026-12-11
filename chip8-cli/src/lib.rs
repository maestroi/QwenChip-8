//! chip8-cli: frontend only (args, headless PPM output, scripted input, TUI).
//! Exposed as a lib so integration tests can reach render/input/tui; main.rs
//! is the binary entry point.

pub mod input;
pub mod render;
pub mod tui;
