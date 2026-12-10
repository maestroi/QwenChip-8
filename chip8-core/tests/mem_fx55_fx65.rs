// Increment 2.11: load/store FX55/FX65 with the increment_i quirk —
// store/load V0..Vx to/from memory at I, with I += x+1 when the quirk is
// on (SCHIP) and unchanged when off (COSMAC VIP default). Cowgod reference.
use chip8_core::{Emulator, Quirks};

/// Quirks with only the load/store increment quirk flipped on (SCHIP).
fn quirks_inc() -> Quirks {
    Quirks {
        load_store_inc_i: true,
        ..Quirks::default()
    }
}

/// 2.12c-iii-d-2: load/store_inc_i is now the DEFAULT (5-quirks "mem" row ON),
/// so the quirk-OFF cases must pin it off explicitly.
fn quirks_no_inc() -> Quirks {
    Quirks {
        load_store_inc_i: false,
        ..Quirks::default()
    }
}

#[test]
fn fx55_stores_v0_through_vx_without_incr() {
    let mut emu = Emulator::new();
    emu.quirks = quirks_no_inc();
    emu.i = 0x0300;
    emu.v[0] = 0x11;
    emu.v[1] = 0x22;
    emu.v[2] = 0x33;
    emu.memory[0x200] = 0xF2;
    emu.memory[0x201] = 0x55; // F255: store V0..V2 at I
    emu.step();
    assert_eq!(
        &emu.memory[0x0300..0x0303],
        &[0x11, 0x22, 0x33],
        "FX55 must store V0..Vx at I..I+x"
    );
    assert_eq!(emu.i, 0x0300, "quirk off: I must not advance");
    assert_eq!(emu.pc, 0x202, "FX55 advances pc by 2");
}

#[test]
fn fx65_loads_v0_through_vx_without_incr() {
    let mut emu = Emulator::new();
    emu.quirks = quirks_no_inc();
    emu.i = 0x0400;
    emu.memory[0x0400] = 0xAA;
    emu.memory[0x0401] = 0xBB;
    emu.memory[0x0402] = 0xCC;
    emu.memory[0x200] = 0xF2;
    emu.memory[0x201] = 0x65; // F265: load V0..V2 from I
    emu.step();
    assert_eq!(
        &emu.v[0..3],
        &[0xAA, 0xBB, 0xCC],
        "FX65 must load V0..Vx from I..I+x"
    );
    assert_eq!(emu.i, 0x0400, "quirk off: I must not advance");
}

#[test]
fn fx55_incr_i_by_x_plus_1_with_quirk() {
    let mut emu = Emulator::new();
    emu.quirks = quirks_inc();
    emu.i = 0x0500;
    emu.v[0] = 0x01;
    emu.v[3] = 0x04;
    emu.memory[0x200] = 0xF3;
    emu.memory[0x201] = 0x55; // F355: store V0..V3 at I
    emu.step();
    assert_eq!(
        &emu.memory[0x0500..0x0504],
        &[0x01, 0x00, 0x00, 0x04],
        "FX55 must store V0..V3 at I..I+x"
    );
    assert_eq!(
        emu.i, 0x0504,
        "quirk on: I must advance by x+1 (4 registers -> +4)"
    );
}

#[test]
fn fx65_incr_i_by_x_plus_1_with_quirk() {
    let mut emu = Emulator::new();
    emu.quirks = quirks_inc();
    emu.i = 0x0600;
    emu.memory[0x0600] = 0x10;
    emu.memory[0x0601] = 0x20;
    emu.memory[0x0602] = 0x30;
    emu.memory[0x200] = 0xF2;
    emu.memory[0x201] = 0x65; // F265: load V0..V2 from I
    emu.step();
    assert_eq!(
        &emu.v[0..3],
        &[0x10, 0x20, 0x30],
        "FX65 must load V0..V2 from I..I+x"
    );
    assert_eq!(
        emu.i, 0x0603,
        "quirk on: I must advance by x+1 (3 registers -> +3)"
    );
}
