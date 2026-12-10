//! B2 gate tests: the deterministic frame loop.
//!
//! Expected behaviour from GOAL.md line 15 ("About 60 Hz timers and roughly
//! 500-700 instructions per second") and the Timendus guide's FX0A semantics
//! (loop cache `.git/openloop-ref/`: the wait blocks execution but the timers
//! keep running). One frame = one `tick()` plus a FIXED budget of opcodes, so
//! N frames must execute exactly N * `CYCLES_PER_FRAME` cycles when nothing
//! blocks, and the executed-cycle count must be observable and predictable.
//!
//! Against the old code (no public cycle counter): the file does not compile
//! (`no method named cycles`) — that is the red phase.

use chip8_core::machine::{Machine, CYCLES_PER_FRAME};
use chip8_core::quirks::Quirks;

/// ROM of `n` nops (`00 00`), long enough for many frames.
fn nops(n: usize) -> Vec<u8> {
    (0..2 * n).map(|_| 0x00).collect()
}

/// ROM: `F1 0A` (wait-for-key into V1), `70 01`, then padding nops.
fn rom_wait() -> Vec<u8> {
    let mut rom = vec![0xF1, 0x0A, 0x70, 0x01];
    rom.extend_from_slice(&nops(32));
    rom
}

#[test]
fn frame_runs_exactly_cycles_per_frame_nops() {
    // 7 frames on a pure-nop ROM: every cycle executes, so the executed
    // count is exactly 7 * CYCLES_PER_FRAME, and each frame ticks once.
    let mut m = Machine::new(&nops(256), Quirks::default());
    for _ in 0..7 {
        m.frame();
    }
    assert_eq!(m.frames(), 7, "7 frame() calls must count 7 frames");
    assert_eq!(m.ticks(), 7, "one frame = one tick() (60 Hz timer clock)");
    assert_eq!(
        m.cycles(),
        7 * u64::from(CYCLES_PER_FRAME),
        "unblocked frames must execute exactly the fixed budget each"
    );
}

#[test]
fn cycles_per_frame_hits_the_goal_ips_target() {
    // GOAL.md: ~500-700 IPS at a ~60 Hz frame rate.
    let ips = u64::from(CYCLES_PER_FRAME) * 60;
    assert!(
        (500..=700).contains(&ips),
        "CYCLES_PER_FRAME * 60 must land in GOAL's 500-700 IPS window (got {ips})"
    );
}

#[test]
fn fx0a_wait_freezes_cycles_but_not_ticks() {
    // Timendus guide: FX0A blocks execution while the timers keep running.
    // Frame 1 executes only FX0A then blocks; frames 2-3 execute nothing.
    let mut m = Machine::new(&rom_wait(), Quirks::default());
    m.frame();
    m.frame();
    m.frame();
    assert_eq!(
        m.cycles(),
        1,
        "a blocked FX0A must freeze the executed-cycle count at 1"
    );
    assert_eq!(m.ticks(), 3, "timers must keep ticking while FX0A blocks");

    // Pressing a key resumes: the next frame executes the full budget
    // (FX0A completes, `70 01`, then nops up to CYCLES_PER_FRAME).
    m.set_key(3, true);
    m.frame();
    assert_eq!(
        m.cycles(),
        1 + u64::from(CYCLES_PER_FRAME),
        "after resume the frame budget runs again, deterministically"
    );
    assert_eq!(m.v(1), 3, "FX0A stores the pressed key on resume");
}
