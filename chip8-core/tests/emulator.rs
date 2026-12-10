//! Emulator slice tests (PLAN.md Phase 0a): `Emulator::new(rom, quirks)`
//! wires memory/screen, and `step()` decodes 00E0 (CLS) and 0000 (nop).
//!
//! Expected values are documented opcode semantics (Wikipedia "CHIP-8"
//! instruction set, Cowgod's reference: 00E0 = clear the display; 0000 =
//! nop/no operation) and the ROM bytes appear verbatim in PLAN.md's own
//! CLS fixture (`printf '\x00\xe0'`).

use chip8_core::emulator::Emulator;
use chip8_core::quirks::Quirks;

/// ROM with a pre-set pixel? No — the screen starts blank; tests set pixels
/// via the public `screen` field (ARCHITECTURE.md interface).

#[test]
fn new_loads_rom_and_starts_blank_screen() {
    let rom = [0x00_u8, 0xE0]; // CLS
    let em = Emulator::new(&rom, Quirks::default()).expect("small ROM loads");
    assert!(!em.pixel(0, 0));
    assert!(!em.pixel(63, 31));
    assert!(!em.beep_flag);
}

#[test]
fn new_rejects_oversize_rom() {
    // RAM is 4096 bytes, ROM loads at ROM_ADDRESS (0x200): 4096 bytes cannot fit.
    let big = vec![0_u8; 4096];
    assert!(Emulator::new(&big, Quirks::default()).is_err());
}

#[test]
fn step_cls_clears_set_pixels() {
    let rom = [0x00_u8, 0xE0]; // 00E0: CLS (documented)
    let mut em = Emulator::new(&rom, Quirks::default()).expect("small ROM loads");
    em.screen.set(3, 4);
    em.screen.set(63, 31);
    assert!(em.pixel(3, 4));
    let cycles = em.step();
    assert!(cycles > 0, "step must report cycles consumed, got {cycles}");
    assert!(!em.pixel(3, 4), "00E0 must clear pixel (3,4)");
    assert!(!em.pixel(63, 31), "00E0 must clear pixel (63,31)");
}

#[test]
fn step_nop_then_cls_runs_both_instructions_in_order() {
    // 0000 (nop) must not clear the screen and must advance PC, so the
    // following 00E0 executes and clears.
    let rom = [0x00_u8, 0x00, 0x00, 0xE0];
    let mut em = Emulator::new(&rom, Quirks::default()).expect("small ROM loads");
    em.screen.set(1, 1);
    em.step(); // nop
    assert!(em.pixel(1, 1), "0000 (nop) must not clear the screen");
    em.step(); // CLS
    assert!(!em.pixel(1, 1), "00E0 after nop must clear the screen");
}

/// PC is 12-bit: it wraps at the end of RAM (0x1000), never reads outside
/// the 4 KB address space (documented CHIP-8 addressing, Cowgod reference).
/// A nop ROM stepped past the ROM end must keep stepping, not panic.
#[test]
fn step_wraps_pc_at_ram_end() {
    let rom = [0x00_u8, 0x00]; // nop
    let mut em = Emulator::new(&rom, Quirks::default()).expect("small ROM loads");
    // (RAM_SIZE - ROM_ADDRESS) / 2 steps bring PC to 0x1000; step well past.
    let steps = (4096 - 0x200) / 2 + 16;
    let mut cycles = 0;
    for _ in 0..steps {
        cycles += em.step();
    }
    assert_eq!(
        cycles, steps as u32,
        "every step past the ROM end must execute"
    );
}
