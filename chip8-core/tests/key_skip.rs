// Increment 2.8: key skip — E99E / ExA1 (Cowgod CHIP-8 reference: skip the
// next instruction when the key NAMED IN Vx is pressed / not pressed; a
// skipped instruction advances pc by 4 instead of 2). Keys and Vx are set
// directly in the test via Emulator::keys / Emulator::v.
use chip8_core::Emulator;

#[test]
fn skip_e99e_when_key_pressed() {
    let mut emu = Emulator::new();
    emu.v[0] = 3; // V0 holds key number 3
    emu.keys[3] = true;
    emu.memory[0x200] = 0xE0;
    emu.memory[0x201] = 0x9E; // E09E: skip if key V0(=3) is pressed -> true
    emu.step();
    assert_eq!(emu.pc, 0x204, "E99E must skip when the key is pressed");
}

#[test]
fn no_skip_e99e_when_key_not_pressed() {
    let mut emu = Emulator::new();
    emu.v[0] = 3;
    emu.keys[3] = false;
    emu.memory[0x200] = 0xE0;
    emu.memory[0x201] = 0x9E; // E09E: skip if key V0(=3) is pressed -> false
    emu.step();
    assert_eq!(emu.pc, 0x202, "E99E must not skip when the key is up");
}

#[test]
fn skip_exa1_when_key_not_pressed() {
    let mut emu = Emulator::new();
    emu.v[1] = 7; // V1 holds key number 7
    emu.keys[7] = false;
    emu.memory[0x200] = 0xE1;
    emu.memory[0x201] = 0xA1; // E1A1: skip if key V1(=7) is NOT pressed -> true
    emu.step();
    assert_eq!(emu.pc, 0x204, "ExA1 must skip when the named key is up");
}

#[test]
fn no_skip_exa1_when_key_pressed() {
    let mut emu = Emulator::new();
    emu.v[1] = 7;
    emu.keys[7] = true;
    emu.memory[0x200] = 0xE1;
    emu.memory[0x201] = 0xA1; // E1A1: skip if key V1(=7) is NOT pressed -> false
    emu.step();
    assert_eq!(emu.pc, 0x202, "ExA1 must not skip when the key is pressed");
}

#[test]
fn e99e_reads_key_number_from_vx() {
    let mut emu = Emulator::new();
    emu.v[0] = 5; // V0 points at key 5 (up)...
    emu.v[2] = 3; // ...but V2 points at key 3 (down)
    emu.keys[3] = true;
    emu.keys[5] = false;
    emu.memory[0x200] = 0xE2;
    emu.memory[0x201] = 0x9E; // E29E: skip iff key V2(=3) is pressed -> true
    emu.step();
    assert_eq!(emu.pc, 0x204, "E99E must consult Vx, not V0");
}
