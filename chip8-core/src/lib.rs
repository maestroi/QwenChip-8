//! chip8-core — CHIP-8 emulator core: std-only, no `unsafe`, no I/O.
//!
//! Per ARCHITECTURE.md the modules are `vm.rs`, `memory.rs`, `screen.rs`,
//! `keypad.rs`, `quirks.rs`, `emulator.rs`. Module declarations arrive with
//! each module file; `memory`, `screen` and `quirks` landed with the Phase
//! 0a state slice, the rest with their own increments.

pub mod memory;
pub mod quirks;
pub mod screen;
