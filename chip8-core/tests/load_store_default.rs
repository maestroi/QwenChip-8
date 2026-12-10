// Increment 2.12c-iii-d-2: the 5-quirks result screen's row 2 ("mem") state is
// ON (NOTES 2.12c-iii-c), so the load/store quirk must be the DEFAULT config:
// FX55/FX65 advance I by x+1 without setting any flag (SCHIP behaviour, per
// Cowgod; the mem row of the suite's quirks.png demands it).
use chip8_core::Emulator;

#[test]
fn default_config_advances_i_on_fx55() {
    let mut emu = Emulator::new();
    emu.i = 0x0300;
    emu.v[0] = 0xAA;
    emu.v[1] = 0xBB;
    emu.memory[0x200] = 0xF1;
    emu.memory[0x201] = 0x55; // F155: store V0..V1 at I
    emu.step();
    assert_eq!(
        &emu.memory[0x0300..0x0302],
        &[0xAA, 0xBB],
        "FX55 must store V0..Vx at I..I+x"
    );
    assert_eq!(
        emu.i, 0x0302,
        "default config: I must advance by x+1 (2 registers -> +2)"
    );
}

#[test]
fn default_config_advances_i_on_fx65() {
    let mut emu = Emulator::new();
    emu.i = 0x0600;
    emu.memory[0x0600] = 0x12;
    emu.memory[0x0601] = 0x34;
    emu.memory[0x0602] = 0x56;
    emu.memory[0x200] = 0xF2;
    emu.memory[0x201] = 0x65; // F265: load V0..V2 from I
    emu.step();
    assert_eq!(
        &emu.v[0..3],
        &[0x12, 0x34, 0x56],
        "FX65 must load V0..Vx from I..I+x"
    );
    assert_eq!(
        emu.i, 0x0603,
        "default config: I must advance by x+1 (3 registers -> +3)"
    );
}
