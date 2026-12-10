//! chip8-core — CHIP-8 emulator core: std-only, no `unsafe`, no I/O.
//!
//! Per ARCHITECTURE.md the modules are `vm.rs`, `memory.rs`, `screen.rs`,
//! `keypad.rs`, `quirks.rs`, `emulator.rs`. Module declarations arrive with
//! each module file; this scaffold declares none yet because declaring a
//! module whose file does not exist would break `cargo build --workspace`.
