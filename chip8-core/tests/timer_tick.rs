// Increment 2.12c-ii-c-pre: dt/st must decrement once per frame in run_frame.
// Ground truth: the 5-quirks suite's get-frames-per-second-chip8 spins on
// `delay := 180; vE := delay; if vE != 0` (Cowgod CHIP-8 reference: the delay
// and sound timers count down every frame), so without a per-frame decrement
// the body run hangs on the splash screen (NOTES 2.12c-ii-b2/ii-b3).
use chip8_core::Emulator;

#[test]
fn run_frame_decrements_dt_and_st_once() {
    let mut emu = Emulator::new();
    emu.dt = 5;
    emu.st = 3;
    emu.run_frame();
    assert_eq!(
        emu.dt, 4,
        "run_frame must decrement the delay timer once per frame"
    );
    assert_eq!(
        emu.st, 2,
        "run_frame must decrement the sound timer once per frame"
    );
}

#[test]
fn run_frame_decrements_across_multiple_frames() {
    let mut emu = Emulator::new();
    emu.dt = 3;
    emu.st = 1;
    for _ in 0..3 {
        emu.run_frame();
    }
    // 3 frames: dt 3->2->1->0, st 1->0 (st already 0 on the third frame)
    assert_eq!(emu.dt, 0, "dt must tick down each frame");
    assert_eq!(emu.st, 0, "st must tick down each frame");
}

#[test]
fn timers_saturate_at_zero() {
    let mut emu = Emulator::new();
    emu.dt = 0;
    emu.st = 0;
    emu.run_frame();
    assert_eq!(emu.dt, 0, "dt must saturate at 0, never wrap");
    assert_eq!(emu.st, 0, "st must saturate at 0, never wrap");
}
