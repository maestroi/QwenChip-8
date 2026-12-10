// Increment 2.12c-iii-d-5b: v-blank throttling in run_frame — a DxyN draw
// ends the frame immediately. Ground truth: the 5-quirks suite's
// get-frames-per-second test spins an outer loop of 30 draws while dt
// counts down from 180 and expects 6 iterations (quirks-prog.txt:244-256,
// NOTES 2.12c-iii-d-5a-i-2): each 30-draw iteration must consume F frames
// with 30 <= F < 36. Plain OPS_PER_FRAME=10 gives F = 25-26 -> 7 iterations
// -> the row-3 "disp" mark renders OFF instead of the reference's ON.
use chip8_core::Emulator;

/// Program at 0x200 (sprite byte 0x80 at 0x300):
///   0x200: A300  I = 0x300
///   0x202: 7001  v0 += 1        (draw counter)
///   0x204: D001  draw 1 row at (v0, v0) from I
///   0x206: 1202  jump 0x202     (loop)
fn draw_loop_emu() -> Emulator {
    let mut emu = Emulator::new();
    emu.memory[0x200..0x208].copy_from_slice(&[0xA3, 0x00, 0x70, 0x01, 0xD0, 0x01, 0x12, 0x02]);
    emu.memory[0x300] = 0x80;
    emu
}

#[test]
fn draw_ends_the_frame() {
    let mut emu = draw_loop_emu();
    emu.run_frame();
    // Old 10-instruction frame runs A300,7001,D,1202 x3 + one more => v0 = 3.
    // Throttled: the frame ends on the first D001 => exactly v0 = 1.
    assert_eq!(
        emu.v[0], 1,
        "a DxyN draw must end the frame (v-blank throttle), so one frame runs exactly one draw"
    );
}

#[test]
fn one_draw_per_frame_steady_state() {
    let mut emu = draw_loop_emu();
    emu.run_frame();
    emu.run_frame();
    // Second frame: 1202 (jump back), 7001, D001 -> ends on the draw. v0 = 2.
    assert_eq!(emu.v[0], 2, "steady state must be one draw per frame");
}

#[test]
fn draw_frame_still_ticks_timers_once() {
    let mut emu = draw_loop_emu();
    emu.dt = 5;
    emu.st = 4;
    emu.run_frame();
    assert_eq!(
        emu.dt, 4,
        "an early (draw-ended) frame still ticks dt exactly once"
    );
    assert_eq!(
        emu.st, 3,
        "an early (draw-ended) frame still ticks st exactly once"
    );
}

#[test]
fn non_draw_program_runs_full_frame() {
    let mut emu = Emulator::new();
    // 0x200: 7001 v0 += 1; 0x202: 1200 jump 0x200 — no draws at all.
    emu.memory[0x200..0x204].copy_from_slice(&[0x70, 0x01, 0x12, 0x00]);
    emu.run_frame();
    assert_eq!(
        emu.v[0], 5,
        "a program with no DxyN still runs the full OPS_PER_FRAME instructions"
    );
}
