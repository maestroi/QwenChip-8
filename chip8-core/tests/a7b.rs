//! A7b gate tests: timer decay in `Machine::tick()` at ~60 Hz.
//!
//! Expected behaviour from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`: the
//! delay/sound timers count down at 60 Hz and stop at 0 — they never wrap).
//! One `frame()` = one `tick()` (the CLI drives frames at ~60 Hz), so each
//! frame must decrement both timers by exactly 1. The delay timer is observed
//! through an FX07 read-back (the only public read path); the sound timer
//! only through `beep()`. Against the old code (`tick()` only bumps the
//! counter): the delay read-back keeps the FX15 value and `beep()` never
//! clears, so the asserts fail with wrong values.
//!
//! Frame-based tests pad the ROM with repeated `60 00 / F0 07` read-back
//! pairs so PC (which walks forward 2 bytes per cycle, 20 bytes per frame)
//! still lands on a read-back pair when the test reads the timer back.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// ROM = `setup` followed by `pairs` repeated `60 00 / F0 07` read-backs.
fn rom_with_readbacks(setup: &[u8], pairs: usize) -> Vec<u8> {
    let mut rom = setup.to_vec();
    for _ in 0..pairs {
        rom.extend_from_slice(&[0x60, 0x00, 0xF0, 0x07]);
    }
    rom
}

#[test]
fn frame_decay_delay_timer() {
    // V0=5, FX15 (delay=5); then 2 frames = 2 ticks, so the delay must be
    // 3 when FX07 reads it back. Old code: no decay -> 5.
    let rom = rom_with_readbacks(&[0x60, 0x05, 0xF0, 0x15], 21);
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(2); // V0=5; delay=5; PC at the read-back run
    m.frame();
    m.frame();
    m.run_cycles(2); // V0=0; V0 := delay (PC is on a read-back pair)
    assert_eq!(
        m.v(0),
        3,
        "each frame must tick the delay timer down by 1 (no decay: 5)"
    );
}

#[test]
fn tick_decay_clamps_at_zero() {
    // delay=2, then 10 ticks: the timer must stop at 0, never wrap.
    // Old code: stays 2. Unclamped decay: 2-10 wraps to 248.
    let mut m = Machine::new(
        &[0x60, 0x02, 0xF0, 0x15, 0x60, 0x00, 0xF0, 0x07],
        Quirks::default(),
    );
    m.run_cycles(2);
    for _ in 0..10 {
        m.tick();
    }
    m.run_cycles(2); // V0=0; V0 := delay
    assert_eq!(
        m.v(0),
        0,
        "decay must clamp at 0 (no decay: 2; unclamped wrap: 248)"
    );
}

#[test]
fn tick_decay_clears_beep_flag() {
    // V0=3, FX18 (sound=3) -> beep on; 3 ticks drain the sound timer,
    // so beep() must clear. Old code: stays true forever.
    let mut m = Machine::new(&[0x60, 0x03, 0xF0, 0x18], Quirks::default());
    m.run_cycles(2);
    assert!(m.beep(), "FX18 with VX=3 must set the beep flag");
    for _ in 0..3 {
        m.tick();
    }
    assert!(
        !m.beep(),
        "the sound timer must decay to 0 and clear the beep flag"
    );
}

#[test]
fn both_timers_decay_one_per_tick_independently() {
    // delay=5 AND sound=5, then ONE tick: delay reads back 4 and beep stays
    // on (sound=4 > 0). Discriminates against a merged-timer or
    // delay-only-decay bug. Old code: delay read-back 5.
    let mut m = Machine::new(
        &[
            0x60, 0x05, 0xF0, 0x15, 0x60, 0x05, 0xF0, 0x18, 0x60, 0x00, 0xF0, 0x07, 0x60, 0x00,
            0xF0, 0x07,
        ],
        Quirks::default(),
    );
    m.run_cycles(6); // both timers = 5; PC on the read-back pair
    assert!(m.beep());
    m.tick();
    m.run_cycles(2); // V0=0; V0 := delay
    assert_eq!(
        m.v(0),
        4,
        "one tick must decrement the delay timer by exactly 1 (no decay: 5)"
    );
    assert!(
        m.beep(),
        "the sound timer must still be above 0 after one tick"
    );
}

#[test]
fn one_frame_is_one_tick_of_decay() {
    // Pins the ~60 Hz rate: 3 frames must advance the tick counter by
    // exactly 3 AND decay the delay timer by exactly 3 (delay 10 -> 7).
    let rom = rom_with_readbacks(&[0x60, 0x0A, 0xF0, 0x15], 31);
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(2); // delay = 10
    let t0 = m.ticks();
    m.frame();
    m.frame();
    m.frame();
    assert_eq!(
        m.ticks() - t0,
        3,
        "one frame must be exactly one ~60 Hz tick"
    );
    m.run_cycles(2); // V0=0; V0 := delay
    assert_eq!(
        m.v(0),
        7,
        "3 frames must decay the delay timer by exactly 3"
    );
    assert_eq!(
        m.pc(),
        ROM_BASE + 4 + 60 + 4,
        "PC sanity: setup + 3 frames (60 bytes) + the read-back pair"
    );
}
