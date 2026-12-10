//! CHIP-8 emulator core.
//!
//! WS1a bootstrap: the crate exists with one public item; `machine.rs`, `cpu.rs`
//! and `quirks.rs` (re-exported from here) arrive in later increments.

#![deny(unsafe_code)]

/// Crate version, taken from `chip8-core/Cargo.toml` at compile time.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
