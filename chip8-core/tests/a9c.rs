//! A9c (1/3) gate tests: the store opcode `FX55`.
//!
//! Expected behaviour from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! "For FX55, the value of each variable register from V0 to VX
//! inclusive (if X is 0, then only V0) will be stored in successive
//! memory addresses, starting with the one that's stored in I. V0 will
//! be stored at the address in I, V1 will be stored in I + 1, and so on,
//! until VX is stored in I + X."). The original COSMAC VIP incremented
//! I while it worked, "after the instruction was finished, I would end
//! up being set to the new value I + X + 1" — that increment is this
//! project's default (PLAN A9c 1/3); the `load_store_inc` flag wiring
//! (flag-ON leaves I unchanged) lands in A9c 3/3.
//!
//! ROM note: corax+ FX55/FX65 sites are all followed by ANNN resets
//! (polarity-neutral); the only committed ROM that discriminates the
//! increment default is danm8ku 0x2d4 (draw loop, I = 0x203) — C1 work,
//! not chased here. Unit tests below pin the guide's documented values.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// Run a ROM made of fixed 2-byte opcodes; returns the machine.
fn run_rom(rom: &[u8], cycles: u32) -> Machine {
    let mut m = Machine::new(rom, Quirks::default());
    m.run_cycles(cycles);
    m
}

// --- The documented store: V0..VX at I..I+X --------------------------------

#[test]
fn op_fx55_stores_only_v0_when_x_is_zero() {
    // Guide: "if X is 0, then only V0" is stored, at the address in I.
    // VIP default: I ends at I + 0 + 1.
    let m = run_rom(&[0xA3, 0x00, 0x60, 0xAB, 0xF0, 0x55], 3);
    assert_eq!(
        m.memory()[0x300],
        0xAB,
        "FX55 must store V0 at the address in I"
    );
    assert_eq!(
        m.memory()[0x301],
        0,
        "FX55 with X=0 must store exactly one byte (a V0..VF store would write more)"
    );
    assert_eq!(
        m.i(),
        0x301,
        "FX55 (VIP default) must end with I = I + X + 1"
    );
}

#[test]
fn op_fx55_stores_v0_through_vx_in_order() {
    // V0..V4 = 0xA0..0xA4, I = 0x400, F455 -> memory[0x400..0x405] in
    // register order; I ends at 0x400 + 4 + 1 = 0x405. A bug that
    // stored in reverse order or skipped a register fails here.
    let m = run_rom(
        &[
            0xA4, 0x00, 0x60, 0xA0, 0x61, 0xA1, 0x62, 0xA2, 0x63, 0xA3, 0x64, 0xA4, 0xF4, 0x55,
        ],
        7,
    );
    assert_eq!(
        [
            m.memory()[0x400],
            m.memory()[0x401],
            m.memory()[0x402],
            m.memory()[0x403],
            m.memory()[0x404],
        ],
        [0xA0, 0xA1, 0xA2, 0xA3, 0xA4],
        "FX55 must store V0..VX at I..I+X in register order"
    );
    assert_eq!(
        m.i(),
        0x405,
        "FX55 (VIP default) must end with I = I + X + 1"
    );
}

#[test]
fn op_fx55_stops_at_x_and_not_vf() {
    // V5 = 0xEE is set but NOT stored (X = 4): a bug that always stored
    // V0..VF (or used V15 as the last register) would put 0xEE at
    // 0x405; the byte there must stay 0.
    let m = run_rom(
        &[
            0xA4, 0x00, 0x60, 0xA0, 0x61, 0xA1, 0x62, 0xA2, 0x63, 0xA3, 0x64, 0xA4, 0x65, 0xEE,
            0xF4, 0x55,
        ],
        8,
    );
    assert_eq!(
        m.memory()[0x405],
        0,
        "FX55 must store exactly X+1 bytes (V5 = 0xEE must not leak past I+X)"
    );
}

// --- Guards: nothing else changes ------------------------------------------

#[test]
fn op_fx55_leaves_registers_untouched_and_advances_pc() {
    // The store reads registers; it must not write any of them, and the
    // PC advances by 2 per instruction.
    let m = run_rom(
        &[
            0xA4, 0x00, 0x60, 0xA0, 0x61, 0xA1, 0x62, 0xA2, 0x63, 0xA3, 0x64, 0xA4, 0xF4, 0x55,
        ],
        7,
    );
    assert_eq!(m.v(0), 0xA0, "FX55 must not modify V0");
    assert_eq!(m.v(4), 0xA4, "FX55 must not modify VX");
    assert_eq!(m.v(5), 0, "FX55 must not modify V5");
    assert_eq!(m.v(0xF), 0, "FX55 must not modify VF");
    assert_eq!(m.pc(), ROM_BASE + 14, "FX55 must advance the PC by 2");
}
