// Increment 3.3a-i: strengthen the M6 check with the real test ROM. Loading
// roms/7-beep.ch8 must drive the sound timer: the ROM's FX15/FX18 writes make
// st non-zero within the first frames, and the M6 sound flag is set
// (3.3: the FX15/FX18 arms in step() set `self.sound = self.st != 0`).
// This is the ground truth today's m6 checker (exit-0 only) lacks. The
// per-frame dt/st decrement is NOT re-asserted here — tests/timer_tick.rs
// already pins it (2.12c-ii-c-pre). roms/ is git-ignored, so the test skips
// when the ROM is absent (fresh clones/CI build and unit-test only, per PLAN).
use chip8_core::Emulator;
use std::fs;

#[test]
fn beep_rom_sets_sound_timer_and_flag() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/7-beep.ch8");
    let bytes = match fs::read(path) {
        Ok(b) => b,
        Err(_) => {
            eprintln!("skip: roms/7-beep.ch8 not present (git-ignored)");
            return;
        }
    };
    let mut emu = Emulator::new();
    emu.load_rom(&bytes).expect("7-beep.ch8 must load");
    // The ROM's first FX18/FX15 writes land within the first few frames;
    // use a bounded budget (60 frames) rather than an exact frame count.
    let mut frames = 0;
    while emu.st == 0 && frames < 60 {
        emu.run_frame();
        frames += 1;
    }
    assert_ne!(
        emu.st, 0,
        "sound timer never became non-zero within 60 frames"
    );
    assert!(
        emu.sound,
        "sound flag not set while the sound timer is non-zero"
    );
}
