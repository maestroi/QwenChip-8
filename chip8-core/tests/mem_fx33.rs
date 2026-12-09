// Increment 2.10c: memory op FX33 BCD — store the hundreds/tens/ones digits
// of Vx at I, I+1, I+2 (Cowgod CHIP-8 reference).
use chip8_core::Emulator;

#[test]
fn fx33_writes_bcd_of_255() {
    let mut emu = Emulator::new();
    emu.i = 0x0300;
    emu.v[0] = 255;
    emu.memory[0x200] = 0xF0;
    emu.memory[0x201] = 0x33; // F033: BCD of V0
    emu.step();
    assert_eq!(
        &emu.memory[0x0300..0x0303],
        &[0x02, 0x05, 0x05],
        "FX33 must write hundreds/tens/ones of 255 as 02/05/05"
    );
    assert_eq!(emu.pc, 0x202, "FX33 advances pc by 2");
}

#[test]
fn fx33_writes_bcd_of_9() {
    let mut emu = Emulator::new();
    emu.i = 0x0400;
    emu.v[2] = 9;
    emu.memory[0x200] = 0xF2;
    emu.memory[0x201] = 0x33; // F233: BCD of V2
    emu.step();
    assert_eq!(
        &emu.memory[0x0400..0x0403],
        &[0x00, 0x00, 0x09],
        "FX33 must write 9 as 00/00/09"
    );
}

#[test]
fn fx33_uses_the_named_register() {
    let mut emu = Emulator::new();
    emu.i = 0x0600;
    emu.v[0] = 99; // must not be read
    emu.v[3] = 42;
    emu.memory[0x200] = 0xF3;
    emu.memory[0x201] = 0x33; // F333: BCD of V3
    emu.step();
    assert_eq!(
        &emu.memory[0x0600..0x0603],
        &[0x00, 0x04, 0x02],
        "FX33 must use Vx where x is the register nibble"
    );
}
