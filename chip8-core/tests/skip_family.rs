// Increment 2.1: skip family — 3xKK / 4xKK / 5xy0 / 9xy0 (Cowgod CHIP-8
// reference: skip the next instruction when the condition holds; pc then
// advances by 4 instead of 2).
use chip8_core::Emulator;

#[test]
fn skip_3xkk_when_vx_equals_kk() {
    let mut emu = Emulator::new();
    emu.v[0] = 0x05;
    emu.memory[0x200] = 0x30;
    emu.memory[0x201] = 0x05; // 3005: skip if V0 == 5 -> true
    emu.step();
    assert_eq!(
        emu.pc, 0x204,
        "3xKK must skip the next instruction when Vx == KK"
    );
}

#[test]
fn no_skip_3xkk_when_vx_differs() {
    let mut emu = Emulator::new();
    emu.v[0] = 0x06;
    emu.memory[0x200] = 0x30;
    emu.memory[0x201] = 0x05; // 3005: skip if V0 == 5 -> false
    emu.step();
    assert_eq!(emu.pc, 0x202, "3xKK must not skip when Vx != KK");
}

#[test]
fn skip_4xkk_when_vx_differs() {
    let mut emu = Emulator::new();
    emu.v[2] = 0x01;
    emu.memory[0x200] = 0x42;
    emu.memory[0x201] = 0x02; // 4202: skip if V2 != 2 -> true
    emu.step();
    assert_eq!(
        emu.pc, 0x204,
        "4xKK must skip the next instruction when Vx != KK"
    );
}

#[test]
fn no_skip_4xkk_when_vx_equals_kk() {
    let mut emu = Emulator::new();
    emu.v[2] = 0x02;
    emu.memory[0x200] = 0x42;
    emu.memory[0x201] = 0x02; // 4202: skip if V2 != 2 -> false
    emu.step();
    assert_eq!(emu.pc, 0x202, "4xKK must not skip when Vx == KK");
}

#[test]
fn skip_5xy0_when_vx_equals_vy() {
    let mut emu = Emulator::new();
    emu.v[1] = 0x42;
    emu.v[2] = 0x42;
    emu.memory[0x200] = 0x51;
    emu.memory[0x201] = 0x20; // 5120: skip if V1 == V2 -> true
    emu.step();
    assert_eq!(
        emu.pc, 0x204,
        "5xy0 must skip the next instruction when Vx == Vy"
    );
}

#[test]
fn no_skip_5xy0_when_vx_differs() {
    let mut emu = Emulator::new();
    emu.v[1] = 0x42;
    emu.v[2] = 0x43;
    emu.memory[0x200] = 0x51;
    emu.memory[0x201] = 0x20; // 5120: skip if V1 == V2 -> false
    emu.step();
    assert_eq!(emu.pc, 0x202, "5xy0 must not skip when Vx != Vy");
}

#[test]
fn skip_9xy0_when_vx_differs() {
    let mut emu = Emulator::new();
    emu.v[3] = 0x0A;
    emu.v[4] = 0x0B;
    emu.memory[0x200] = 0x93;
    emu.memory[0x201] = 0x40; // 9340: skip if V3 != V4 -> true
    emu.step();
    assert_eq!(
        emu.pc, 0x204,
        "9xy0 must skip the next instruction when Vx != Vy"
    );
}

#[test]
fn no_skip_9xy0_when_vx_equals_vy() {
    let mut emu = Emulator::new();
    emu.v[3] = 0x0B;
    emu.v[4] = 0x0B;
    emu.memory[0x200] = 0x93;
    emu.memory[0x201] = 0x40; // 9340: skip if V3 != V4 -> false
    emu.step();
    assert_eq!(emu.pc, 0x202, "9xy0 must not skip when Vx == Vy");
}
