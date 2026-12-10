//! chip8-core — CHIP-8 emulator core: std-only, no `unsafe`, no I/O.
//!
//! Per ARCHITECTURE.md the modules are `vm.rs`, `memory.rs`, `screen.rs`,
//! `keypad.rs`, `quirks.rs`, `emulator.rs`. Module declarations arrive with
//! each module file; `memory`, `screen` and `quirks` landed with the Phase
//! 0a state slice, `emulator` with the 00E0/0000 slice, the rest with their
//! own increments.

pub mod emulator;
pub mod memory;
pub mod quirks;
pub mod screen;
