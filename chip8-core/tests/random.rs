// Increment 2.6 (PLAN 2.6): CxKK — Vx = random & KK (Cowgod's CHIP-8
// technical reference). The RNG is a xorshift32 state (Marsaglia, "Xorshift
// RNGs", 2003: x ^= x<<13; x ^= x>>17; x ^= x<<5) with a fixed seed, so runs
// are deterministic and reproducible. 6xKK/Annn are pinned in load_set_i.rs.
use chip8_core::Emulator;

// The seed the emulator's xorshift state starts from (fixed constant in
// lib.rs); duplicated here so the expected sequence is computed independently.
const RNG_SEED: u32 = 0x1337;

/// One documented step of the Marsaglia xorshift32 recurrence.
fn xorshift32(x: u32) -> u32 {
    let mut x = x;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    x
}

/// Write CxKK at the current pc and execute it.
fn draw(emu: &mut Emulator, reg: usize, kk: u8) {
    emu.memory[emu.pc as usize] = 0xC0 | reg as u8;
    emu.memory[(emu.pc + 1) as usize] = kk;
    emu.step();
}

#[test]
fn random_masked_by_kk() {
    let mut emu = Emulator::new();
    let mut saw_nonzero = false;
    for _ in 0..32 {
        draw(&mut emu, 7, 0x0F);
        assert!(emu.v[7] <= 0x0F, "CxKK must mask the random byte with KK");
        saw_nonzero |= emu.v[7] != 0;
    }
    assert!(saw_nonzero, "CxKK draws must not all be zero");
}

#[test]
fn random_follows_documented_xorshift_sequence() {
    let mut emu = Emulator::new();
    let mut state = RNG_SEED;
    for _ in 0..4 {
        state = xorshift32(state);
        draw(&mut emu, 0, 0xFF);
        assert_eq!(
            emu.v[0],
            (state & 0xFF) as u8,
            "CxKK must store the xorshift32 state masked with KK"
        );
    }
    assert_eq!(emu.pc, 0x208, "step must advance pc by 2");
}

#[test]
fn random_is_deterministic_from_seed() {
    let mut a = Emulator::new();
    let mut b = Emulator::new();
    for _ in 0..8 {
        draw(&mut a, 1, 0xFF);
        draw(&mut b, 1, 0xFF);
        assert_eq!(
            a.v[1], b.v[1],
            "fresh emulators must produce the same random sequence"
        );
    }
}
