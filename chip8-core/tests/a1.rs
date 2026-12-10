//! A1 gate tests: `6XNN`, `7XNN`, `8XY0`, `ANNN` (Group A, registers/memory).
//!
//! Expected values come from the upstream disassembly trace of
//! `roms/2-ibm-logo.ch8` (loop cache `.git/openloop-ref/2-ibm-logo.8o`,
//! Timendus): the ROM head is
//! `00 e0 | a2 2a | 60 0c | 61 08 | d0 1f | 70 09 | a2 39` =
//! clear, `i := ibm-0-0` (I=0x22A), `v0 := 12`, `v1 := 8`, sprite (nop until
//! A4), `v0 += 9` (V0=21), `i := ibm-1-0` (I=0x239). Semantics per the
//! wiki opcode table: Vx=NN, Vx+=NN (carry unchanged), Vx=Vy, I=NNN.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

const IBM_LOGO: &[u8] = include_bytes!("../../roms/2-ibm-logo.ch8");

#[test]
fn ibm_logo_head_sets_i_and_v_registers_per_reference_trace() {
    let mut m = Machine::new(IBM_LOGO, Quirks::default());
    m.run_cycles(4); // 00E0, A22A, 600C, 6108
    assert_eq!(m.i(), 0x22A, "A22A must set I (trace: i := ibm-0-0)");
    assert_eq!(m.v(0), 12, "600C must set V0=12 (trace: v0 := 12)");
    assert_eq!(m.v(1), 8, "6108 must set V1=8 (trace: v1 := 8)");
    assert_eq!(
        m.pc(),
        ROM_BASE + 8,
        "four 2-byte instructions advance PC by 8"
    );
}

#[test]
fn ibm_logo_7xnn_adds_and_annn_follows_per_reference_trace() {
    let mut m = Machine::new(IBM_LOGO, Quirks::default());
    m.run_cycles(6); // ... d01f (nop until A4), 7009
    assert_eq!(m.v(0), 21, "7009 must add 9 to V0=12 (trace: v0 += 9)");
    assert_eq!(m.i(), 0x22A, "7XNN must not change I");
    m.run_cycles(1); // A239
    assert_eq!(m.i(), 0x239, "A239 must set I (trace: i := ibm-1-0)");
}

#[test]
fn op_6xnn_sets_only_vx() {
    let mut m = Machine::new(&[0x62, 0x35], Quirks::default());
    m.run_cycles(1);
    assert_eq!(m.v(2), 0x35, "6XNN: Vx = NN");
    assert_eq!(m.v(0), 0, "other registers stay 0");
    assert_eq!(m.i(), 0, "6XNN must not touch I");
}

#[test]
fn op_7xnn_wraps_and_leaves_other_registers_alone() {
    let mut m = Machine::new(&[0x63, 0xFF, 0x73, 0x02], Quirks::default());
    m.run_cycles(2);
    assert_eq!(m.v(3), 1, "7XNN wraps: 0xFF + 2 = 1 (mod 256)");
    assert_eq!(m.v(0), 0, "7XNN touches only Vx");
}

#[test]
fn op_8xy0_copies_vy_to_vx() {
    let mut m = Machine::new(&[0x61, 0x08, 0x80, 0x10], Quirks::default());
    m.run_cycles(2);
    assert_eq!(m.v(0), 8, "8XY0: Vx = Vy (V0 = V1 = 8)");
    assert_eq!(m.v(1), 8, "Vy is not cleared");
}

#[test]
fn op_8xy1_or_after_a6a() {
    // Re-recorded golden (A6a, 2026-12-10): this test previously asserted
    // 8XY1 (0x8011) was a nop — a golden of our own pre-A6a output. Per the
    // Timendus guide (loop cache write-a-chip-8-emulator), 8XY1 sets
    // Vx := Vx OR Vy: here V0=0x08 OR V1=0x03 -> V0=0x0B, V1 untouched.
    let mut m = Machine::new(&[0x60, 0x08, 0x61, 0x03, 0x80, 0x11], Quirks::default());
    m.run_cycles(3);
    assert_eq!(
        m.v(0),
        0x0B,
        "8XY1: V0 = V0 OR V1 = 0x08 | 0x03 = 0x0B (not nop 0x08, not copy 0x03)"
    );
    assert_eq!(m.v(1), 0x03, "8XY1 does not affect Vy");
}

#[test]
fn annn_sets_i_without_touching_registers() {
    let mut m = Machine::new(&[0xA3, 0x00], Quirks::default());
    m.run_cycles(1);
    assert_eq!(m.i(), 0x300, "ANNN: I = NNN");
    assert_eq!(m.v(0), 0, "ANNN must not touch V registers");
    assert_eq!(m.pc(), ROM_BASE + 2, "ANNN is a 2-byte instruction");
}
