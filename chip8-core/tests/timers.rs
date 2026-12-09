// Increment 2.9: timers + key wait — FX07 / FX15 / FX18 / FX0A (Cowgod CHIP-8
// reference: FX07 Vx = delay timer; FX15 delay timer = Vx and sound timer = Vx;
// FX18 sound timer = Vx; FX0A wait for a key press and store it in Vx). Timers
// and keys are set directly in the test via Emulator::dt / st / keys / v.
use chip8_core::Emulator;

#[test]
fn fx07_reads_delay_timer() {
    let mut emu = Emulator::new();
    emu.dt = 42;
    emu.memory[0x200] = 0xF2;
    emu.memory[0x201] = 0x07; // F207: V2 = delay timer
    emu.step();
    assert_eq!(emu.v[2], 42, "FX07 must load Vx with the delay timer");
    assert_eq!(emu.pc, 0x202, "FX07 advances pc by 2");
}

#[test]
fn fx15_sets_delay_and_sound_timer() {
    let mut emu = Emulator::new();
    emu.v[0] = 7;
    emu.memory[0x200] = 0xF0;
    emu.memory[0x201] = 0x15; // F015: dt = V0, st = V0
    emu.step();
    assert_eq!(emu.dt, 7, "FX15 must set the delay timer to Vx");
    assert_eq!(emu.st, 7, "FX15 must set the sound timer to Vx");
    assert_eq!(emu.pc, 0x202, "FX15 advances pc by 2");
}

#[test]
fn fx18_sets_sound_timer_only() {
    let mut emu = Emulator::new();
    emu.dt = 5; // must stay untouched
    emu.v[1] = 9;
    emu.memory[0x200] = 0xF1;
    emu.memory[0x201] = 0x18; // F118: st = V1
    emu.step();
    assert_eq!(emu.st, 9, "FX18 must set the sound timer to Vx");
    assert_eq!(emu.dt, 5, "FX18 must not touch the delay timer");
    assert_eq!(emu.pc, 0x202, "FX18 advances pc by 2");
}

#[test]
fn fx0a_without_key_retries() {
    let mut emu = Emulator::new();
    emu.memory[0x200] = 0xF3;
    emu.memory[0x201] = 0x0A; // F30A: wait for a key press
    emu.step();
    assert_eq!(
        emu.pc, 0x200,
        "FX0A with no key pressed must retry (pc rewound)"
    );
    assert_eq!(emu.v[3], 0, "FX0A must not store anything without a key");
    emu.step(); // still no key: retries again, never runs past
    assert_eq!(
        emu.pc, 0x200,
        "FX0A must keep retrying until a key is pressed"
    );
}

#[test]
fn fx0a_with_key_stores_and_advances() {
    let mut emu = Emulator::new();
    emu.keys[4] = true;
    emu.memory[0x200] = 0xF3;
    emu.memory[0x201] = 0x0A; // F30A: wait for a key press
    emu.step();
    assert_eq!(emu.v[3], 4, "FX0A must store the pressed key number in Vx");
    assert_eq!(emu.pc, 0x202, "FX0A advances pc by 2 once a key is pressed");
}
