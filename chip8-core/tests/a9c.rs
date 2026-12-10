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
//! project's default (PLAN A9c 1/3); the `load_store_inc` flag
//! (flag-ON leaves I unchanged) is wired in A9c 3/3, tested below.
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

// --- A9c (2/3): the load opcode FX65 ---------------------------------------

/// Round trip: FX55 stores V0..V4, then FX65 reads them back into
/// registers that were overwritten with sentinel values in between.
#[test]
fn op_fx65_loads_memory_back_into_v0_through_vx() {
    let m = run_rom(
        &[
            0xA4, 0x00, // 1  I = 0x400
            0x60, 0xA0, // 2  V0 = 0xA0
            0x61, 0xA1, // 3  V1 = 0xA1
            0x62, 0xA2, // 4  V2 = 0xA2
            0x63, 0xA3, // 5  V3 = 0xA3
            0x64, 0xA4, // 6  V4 = 0xA4
            0xF4, 0x55, // 7  store V0..V4 at 0x400..0x404, I -> 0x405
            0xA4, 0x00, // 8  I = 0x400 again
            0x60, 0xBB, // 9  overwrite V0..V4 with sentinels
            0x61, 0xCC, // 10
            0x62, 0xDD, // 11
            0x63, 0xEE, // 12
            0x64, 0xFF, // 13
            0xF4, 0x65, // 14 load 0x400..0x404 into V0..V4, I -> 0x405
        ],
        14,
    );
    assert_eq!(
        [m.v(0), m.v(1), m.v(2), m.v(3), m.v(4)],
        [0xA0, 0xA1, 0xA2, 0xA3, 0xA4],
        "FX65 must load memory I..I+X into V0..VX in order"
    );
    assert_eq!(
        m.v(5),
        0,
        "FX65 must load exactly X+1 bytes (V5 must stay untouched)"
    );
    assert_eq!(
        m.i(),
        0x405,
        "FX65 (VIP default) must end with I = I + X + 1"
    );
}

/// FX33 -> FX65 read-back, mirroring the corax+ `F633`/`F265` digit pattern
/// (NOTES/PLAN A9b: V6 = 137 -> digits 1, 3, 7, then F265 reads V0..V2).
#[test]
fn op_fx65_reads_back_fx33_digits() {
    let m = run_rom(&[0xA4, 0x00, 0x66, 0x89, 0xF6, 0x33, 0xF2, 0x65], 4);
    assert_eq!(
        [m.v(0), m.v(1), m.v(2)],
        [1, 3, 7],
        "FX65 after FX33 must read the digits back in order"
    );
    assert_eq!(
        [m.memory()[0x400], m.memory()[0x401], m.memory()[0x402]],
        [1, 3, 7],
        "FX65 must not overwrite the digits it read"
    );
    assert_eq!(
        m.i(),
        0x403,
        "FX65 with X=2 must end with I = I + 2 + 1 (FX33 leaves I alone)"
    );
}

/// X = 1 loads only V0 and V1: a bug that always loaded V0..VF would
/// replace the V2..V4 sentinels here.
#[test]
fn op_fx65_stops_at_x_and_not_vf() {
    let m = run_rom(
        &[
            0xA4, 0x00, // 1  I = 0x400
            0x60, 0xA0, // 2  V0 = 0xA0
            0x61, 0xA1, // 3  V1 = 0xA1
            0xF1, 0x55, // 4  store V0..V1 at 0x400..0x401, I -> 0x402
            0xA4, 0x00, // 5  I = 0x400
            0x60, 0xBB, // 6  sentinels
            0x61, 0xCC, // 7
            0x62, 0xDD, // 8
            0x63, 0xEE, // 9
            0x64, 0xFF, // 10
            0xF1, 0x65, // 11 load 2 bytes, I -> 0x402
        ],
        11,
    );
    assert_eq!(
        [m.v(0), m.v(1)],
        [0xA0, 0xA1],
        "FX65 must load V0..VX (X = 1 here)"
    );
    assert_eq!(
        [m.v(2), m.v(3), m.v(4)],
        [0xDD, 0xEE, 0xFF],
        "FX65 must not load past VX (V2..V4 sentinels must survive)"
    );
    assert_eq!(m.i(), 0x402, "FX65 with X=1 must end with I = I + 1 + 1");
}

/// Guard: FX65 reads memory and writes no memory at all; the PC advances.
#[test]
fn op_fx65_leaves_memory_untouched_and_advances_pc() {
    let m = run_rom(
        &[
            0xA4, 0x00, // 1
            0x60, 0xA0, // 2
            0x61, 0xA1, // 3
            0xF1, 0x55, // 4  store
            0xA4, 0x00, // 5
            0x60, 0xBB, // 6
            0x61, 0xCC, // 7
            0xF1, 0x65, // 8  load
        ],
        8,
    );
    assert_eq!(
        [m.memory()[0x400], m.memory()[0x401], m.memory()[0x402]],
        [0xA0, 0xA1, 0],
        "FX65 must not write memory"
    );
    assert_eq!(m.pc(), ROM_BASE + 16, "FX65 must advance the PC by 2");
}

// --- A9c (3/3): the `load_store_inc` quirk ---------------------------------
//
// quirks.rs doc grammar: "FX55/FX65 leave I unchanged instead of incrementing
// it" — flag ON is the modern (CHIP-48/SUPER-CHIP) behaviour the Timendus
// guide describes ("modern interpreters ... used a temporary variable for
// indexing, so when the instruction was finished, I would still hold the same
// value as it did before"); the default (flag off) keeps the VIP increment
// pinned by the tests above. The store/load itself still happens either way.

/// Run a ROM with a specific quirks configuration.
fn run_rom_q(rom: &[u8], cycles: u32, quirks: Quirks) -> Machine {
    let mut m = Machine::new(rom, quirks);
    m.run_cycles(cycles);
    m
}

/// With `load_store_inc` ON, FX55 still stores V0..=VX but leaves I unchanged.
#[test]
fn op_fx55_with_load_store_inc_quirk_leaves_i_unchanged() {
    let quirks = Quirks {
        load_store_inc: true,
        ..Default::default()
    };
    // I = 0x300; V0 = 0xAB; store V0 at I (X = 0).
    let m = run_rom_q(&[0xA3, 0x00, 0x60, 0xAB, 0xF0, 0x55], 3, quirks);
    assert_eq!(
        m.memory()[0x300],
        0xAB,
        "the quirk must not disable the store itself"
    );
    assert_eq!(
        m.i(),
        0x300,
        "load_store_inc ON must leave I unchanged (VIP default would give 0x301)"
    );
}

/// With `load_store_inc` ON, FX65 still loads V0..=VX but leaves I unchanged.
#[test]
fn op_fx65_with_load_store_inc_quirk_leaves_i_unchanged() {
    let quirks = Quirks {
        load_store_inc: true,
        ..Default::default()
    };
    // I = 0x400; V0 = 0x89 (137); FX33 writes digits 1,3,7 at I..I+2
    // (corax+ F633 pattern, verified in A9b) without moving I; FX65 then
    // loads V0 = memory[0x400] = 1 with X = 0.
    let m = run_rom_q(&[0xA4, 0x00, 0x60, 0x89, 0xF0, 0x33, 0xF0, 0x65], 4, quirks);
    assert_eq!(m.v(0), 1, "the quirk must not disable the load itself");
    assert_eq!(
        m.i(),
        0x400,
        "load_store_inc ON must leave I unchanged (VIP default would give 0x401)"
    );
}

/// Guard: the default (flag off) still increments — the two modes differ.
#[test]
fn op_fx55_default_quirks_still_increments_i() {
    let m = run_rom(&[0xA3, 0x00, 0x60, 0xAB, 0xF0, 0x55], 3);
    assert_eq!(
        m.i(),
        0x301,
        "default (flag off) must keep the documented VIP increment I + X + 1"
    );
}
