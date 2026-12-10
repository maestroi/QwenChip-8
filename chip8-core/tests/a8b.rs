//! A8b gate tests: `FX0A` blocking wait-for-key in `cpu.rs`.
//!
//! Expected behaviour from the documented semantics (Timendus
//! "write-a-chip-8-emulator" guide, loop cache `.git/openloop-ref/`:
//! FX0A "blocks; it stops executing instructions and waits for key
//! input"; PC is decremented back over the instruction "unless a key
//! is pressed"; "the timers ... should still be decreased while it's
//! waiting"; "if a key is pressed while this instruction is waiting,
//! its hexadecimal value will be put in VX and execution continues").
//! Documented tie-breaks (the guide does not specify): when several
//! keys are held the lowest-numbered one wins, and a key held before
//! the instruction runs completes it immediately (no blocking).
//!
//! Against the old code (FX0A is a nop) execution just walks past the
//! instruction, so the blocking asserts fail with wrong PC/register
//! values.

use chip8_core::machine::{Machine, ROM_BASE};
use chip8_core::quirks::Quirks;

/// ROM: `F1 0A` (wait-for-key into V1) then `70 01` (V0 += 1), the
/// instruction that must NOT run while the wait blocks.
fn rom_wait() -> Vec<u8> {
    vec![0xF1, 0x0A, 0x70, 0x01]
}

#[test]
fn fx0a_blocks_when_no_key_is_pressed() {
    // No key held: FX0A must block with PC rewound onto the
    // instruction and must not run the following `70 01`.
    // Old code (nop): PC runs to ROM_BASE + 8 and V0 becomes 1.
    let mut m = Machine::new(&rom_wait(), Quirks::default());
    m.run_cycles(4);
    assert_eq!(
        m.pc(),
        ROM_BASE,
        "FX0A must block with PC rewound onto the instruction (nop: PC runs past it)"
    );
    assert_eq!(
        m.v(0),
        0,
        "while blocked the following instruction must not execute (nop: V0 = 1)"
    );
}

#[test]
fn fx0a_stores_key_and_resumes_on_press() {
    // Block first, then press key 3: the wait must end, V1 must hold
    // the key value and execution must continue past the FX0A.
    let mut m = Machine::new(&rom_wait(), Quirks::default());
    m.run_cycles(2); // blocks at the FX0A
    m.set_key(3, true);
    m.run_cycles(2); // resume: V1 = 3, then `70 01` (exactly 2 cycles)
    assert_eq!(
        m.v(1),
        3,
        "FX0A must store the pressed key in Vx (nop: V1 = 0)"
    );
    assert_eq!(
        m.pc(),
        ROM_BASE + 4,
        "execution must continue past the FX0A after the press"
    );
}

#[test]
fn fx0a_completes_immediately_if_key_already_held() {
    // Documented reading of "unless a key is pressed": a key already
    // held when the instruction runs completes it without blocking.
    let mut m = Machine::new(&rom_wait(), Quirks::default());
    m.set_key(7, true);
    m.run_cycles(1);
    assert_eq!(
        m.v(1),
        7,
        "a held key must be stored immediately (nop: V1 = 0)"
    );
    assert_eq!(
        m.pc(),
        ROM_BASE + 2,
        "one cycle must advance PC exactly past the FX0A (no block, no double-advance)"
    );
}

#[test]
fn fx0a_stores_lowest_key_when_several_held() {
    // Documented tie-break: the guide does not say which key wins
    // when several are held; lowest key number is deterministic.
    let mut m = Machine::new(&rom_wait(), Quirks::default());
    m.set_key(9, true);
    m.set_key(2, true);
    m.run_cycles(2);
    assert_eq!(
        m.v(1),
        2,
        "several keys held: the lowest-numbered key must win (nop: V1 = 0)"
    );
}

#[test]
fn fx0a_keeps_waiting_if_key_released_before_resume() {
    // A press that is released before the wait resumes must NOT
    // complete the wait — the keypad state is scanned on resume.
    let mut m = Machine::new(&rom_wait(), Quirks::default());
    m.run_cycles(2); // blocks
    m.set_key(4, true);
    m.set_key(4, false); // released before any run_cycles resumes
    m.run_cycles(4);
    assert_eq!(
        m.pc(),
        ROM_BASE,
        "a released key must not end the wait (nop: PC runs past the FX0A)"
    );
    assert_eq!(m.v(1), 0, "no key was held on resume: V1 must stay 0");
}

#[test]
fn fx0a_timers_keep_decaying_while_waiting() {
    // ROM: V1 = 5; delay = V1 (5); FX0A blocks; then FX07 reads the
    // delay into V3 and `70 01` bumps V0. Four frames: the delay is
    // set to 5 after frame 1's tick and decays once per frame, so by
    // resume it reads back 2. Old code (nop): V2 stays 0 and the
    // delay is read every frame, so the PC/V2 asserts fail.
    let rom = vec![
        0x61, 0x05, // V1 = 5
        0xF1, 0x15, // delay timer = V1
        0xF2, 0x0A, // wait for key -> V2
        0xF3, 0x07, // V3 = delay timer
        0x70, 0x01, // V0 += 1
    ];
    let mut m = Machine::new(&rom, Quirks::default());
    for _ in 0..4 {
        m.frame(); // tick + run_cycles; frames 2-4 block at the FX0A
    }
    assert_eq!(
        m.pc(),
        ROM_BASE + 4,
        "the wait must still block after 4 frames (nop: PC runs past the FX0A)"
    );
    m.set_key(9, true);
    m.run_cycles(3); // resume: V2 = 9, V3 = delay, V0 += 1 (exactly 3 cycles)
    assert_eq!(
        m.v(2),
        9,
        "FX0A must store the pressed key after the wait (nop: V2 = 0)"
    );
    assert_eq!(
        m.v(3),
        2,
        "the delay timer must keep decaying while the FX0A waits (5 set in frame 1, decayed 3 times: 2)"
    );
    assert_eq!(m.pc(), ROM_BASE + 10, "execution resumes after the wait");
}

#[test]
fn fx0a_stores_key_in_vf_when_x_is_f() {
    // `FF 0A`: the x nibble is F, so the key lands in VF.
    let rom = vec![0xFF, 0x0A, 0x70, 0x01];
    let mut m = Machine::new(&rom, Quirks::default());
    m.run_cycles(2); // blocks
    m.set_key(0xC, true);
    m.run_cycles(2);
    assert_eq!(
        m.v(0xF),
        0xC,
        "FX0A with x = F must store the key in VF (nop: VF = 0)"
    );
    assert_eq!(
        m.pc(),
        ROM_BASE + 4,
        "the wait must end and execution continue"
    );
}
