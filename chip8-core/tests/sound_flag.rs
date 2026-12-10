// Increment 3.3: M6 beep fix — the `sound` flag must be driven by the sound
// timer writes: FX15 (dt = Vx, st = Vx) and FX18 (st = Vx) per the Cowgod
// CHIP-8 reference — the beep flag is on while the sound timer is non-zero.
// The flag exists (Emulator::sound) but is never set today, so these tests
// are red until the FX15/FX18 arms in step() drive it. No audio is produced;
// the flag is the observable.
use chip8_core::Emulator;

#[test]
fn fx18_nonzero_sets_sound_flag() {
    let mut emu = Emulator::new();
    emu.v[1] = 9;
    emu.memory[0x200] = 0xF1;
    emu.memory[0x201] = 0x18; // F118: st = V1 = 9
    emu.step();
    assert!(emu.sound, "FX18 with Vx != 0 must set the sound flag");
    assert_eq!(emu.st, 9, "FX18 must set the sound timer to Vx");
    assert_eq!(emu.pc, 0x202, "FX18 advances pc by 2");
}

#[test]
fn fx15_nonzero_sets_sound_flag() {
    let mut emu = Emulator::new();
    emu.v[0] = 7;
    emu.memory[0x200] = 0xF0;
    emu.memory[0x201] = 0x15; // F015: dt = V0, st = V0 = 7
    emu.step();
    assert!(emu.sound, "FX15 with Vx != 0 must set the sound flag");
    assert_eq!(emu.dt, 7, "FX15 must set the delay timer to Vx");
    assert_eq!(emu.st, 7, "FX15 must set the sound timer to Vx");
    assert_eq!(emu.pc, 0x202, "FX15 advances pc by 2");
}

#[test]
fn fx18_zero_clears_sound_flag() {
    let mut emu = Emulator::new();
    emu.sound = true; // a previously sounding beep
    emu.v[2] = 0;
    emu.memory[0x200] = 0xF2;
    emu.memory[0x201] = 0x18; // F218: st = V2 = 0
    emu.step();
    assert!(!emu.sound, "FX18 with Vx == 0 must clear the sound flag");
    assert_eq!(emu.st, 0, "FX18 must set the sound timer to Vx");
}

#[test]
fn fx15_zero_clears_sound_flag() {
    let mut emu = Emulator::new();
    emu.sound = true; // a previously sounding beep
    emu.v[3] = 0;
    emu.memory[0x200] = 0xF3;
    emu.memory[0x201] = 0x15; // F315: dt = V3, st = V3 = 0
    emu.step();
    assert!(!emu.sound, "FX15 with Vx == 0 must clear the sound flag");
    assert_eq!(emu.st, 0, "FX15 must set the sound timer to Vx");
}
