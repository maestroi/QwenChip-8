//! Timer tests for chip8-core: the 60 Hz tick the frontend drives.

use chip8_core::Chip8;

/// FX15 sets the delay timer; `tick` decrements delay and sound (saturating),
/// one tick per 60 Hz frame (GOAL.md: "Timers (delay, sound) tick at 60 Hz").
#[test]
fn tick_decrements_timers() {
    // LD V0,0x05 / LD DT,V0 / LD V1,0x03 / LD ST,V1 / self
    let rom: [u8; 8] = [0x60, 0x05, 0xF0, 0x15, 0x61, 0x03, 0xF1, 0x18];
    let mut c = Chip8::new(&rom).expect("test ROM loads");
    for _ in 0..4 {
        c.step().expect("step");
    }
    assert_eq!(c.delay_timer(), 5);
    assert_eq!(c.sound_timer(), 3);
    for _ in 0..3 {
        c.tick();
    }
    assert_eq!(c.delay_timer(), 2, "delay ticks down");
    assert_eq!(c.sound_timer(), 0, "sound ticks down");
    for _ in 0..5 {
        c.tick();
    }
    assert_eq!(c.delay_timer(), 0, "delay saturates at 0");
    assert_eq!(c.sound_timer(), 0, "sound saturates at 0");
}
