//! CHIP-8 emulator core.
//!
//! WS2/WS3/WS4: `machine.rs` (state, ROM load, screen, counters), `cpu.rs`
//! (opcode execution stub: PC advance + 00E0/0000), `quirks.rs` (toggle
//! flags, all off by default; real defaults in Phase 4 / D1).

#![deny(unsafe_code)]

/// Crate version, taken from `chip8-core/Cargo.toml` at compile time.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod cpu;
pub mod machine;
pub mod quirks;

pub use machine::Machine;
pub use quirks::Quirks;
