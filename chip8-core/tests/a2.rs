//! A2 gate tests: `1NNN`, `2NNN`, `00EE`, `BNNN` (Group A, flow control).
//!
//! Expected values are the documented semantics (loop cache
//! `.git/openloop-ref/write-a-chip-8-emulator`, Timendus guide, treated as
//! data): `1NNN` sets PC=NNN with no increment afterwards; `2NNN` pushes the
//! current PC (the address after the call) and jumps to NNN; `00EE` pops the
//! last address into PC; `BNNN` — project default per PLAN A2, COSMAC VIP
//! original — jumps to NNN + V0 (documented in `quirks.rs`).

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

#[test]
fn op_1nnn_sets_pc_to_nnn_without_increment() {
    let mut m = Machine::new(&[0x12, 0x34], Quirks::default());
    m.run_cycles(1);
    assert_eq!(m.pc(), 0x234, "1NNN: PC = NNN, jumped to directly");
}

#[test]
fn op_2nnn_calls_the_subroutine_at_nnn() {
    // 0x200: 2226 (call 0x226); 0x226: 122C (jump 0x22C).
    let mut rom = [0u8; 0x40];
    rom[0] = 0x22;
    rom[1] = 0x26;
    rom[0x26] = 0x12;
    rom[0x27] = 0x2C;
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(1);
    assert_eq!(m.pc(), 0x226, "2NNN: PC = NNN (call enters the subroutine)");
    m.run_cycles(1);
    assert_eq!(m.pc(), 0x22C, "the subroutine body executes after the call");
}

#[test]
fn call_and_return_nest_lifo() {
    // 0x200: 2226 (call 0x226); 0x202: 122C; 0x226: 2234 (call 0x234);
    // 0x228: 00EE; 0x234: 00EE.
    let mut rom = [0u8; 0x40];
    rom[0] = 0x22;
    rom[1] = 0x26;
    rom[2] = 0x12;
    rom[3] = 0x2C;
    rom[0x26] = 0x22;
    rom[0x27] = 0x34;
    rom[0x28] = 0x00;
    rom[0x29] = 0xEE;
    rom[0x34] = 0x00;
    rom[0x35] = 0xEE;
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(1);
    assert_eq!(m.pc(), 0x226, "outer call enters the first subroutine");
    m.run_cycles(1);
    assert_eq!(m.pc(), 0x234, "inner call nests on top");
    m.run_cycles(1);
    assert_eq!(m.pc(), 0x228, "00EE pops the inner return address (LIFO)");
    m.run_cycles(1);
    assert_eq!(m.pc(), ROM_BASE + 2, "00EE pops the outer return address");
    m.run_cycles(1);
    assert_eq!(m.pc(), 0x22C, "execution resumes after the outer call");
}

#[test]
fn op_bnnn_defaults_to_v0_plus_nnn() {
    // 0x200: 6005 (V0=5); 0x202: B220 -> PC = V0 + NNN = 5 + 0x220 = 0x225.
    let mut m = Machine::new(&[0x60, 0x05, 0xB2, 0x20], Quirks::default());
    m.run_cycles(1);
    assert_eq!(m.pc(), ROM_BASE + 2, "6XNN advances PC normally");
    m.run_cycles(1);
    assert_eq!(m.pc(), 0x225, "BNNN default (COSMAC VIP): PC = V0 + NNN");
}
