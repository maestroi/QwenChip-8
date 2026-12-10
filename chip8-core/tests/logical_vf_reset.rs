// Increment 2.12c-iii-d-1: the logical-op VF-reset quirk (row 1 of the 5-quirks
// result screen). NOTES 2.12c-iii-c decoded the 70-px diff: the suite's documented
// result screen (quirks.png) reports VF = ON for row 1 ("vf"), while our 8xy1/2/3
// arms never touch VF at all (lib.rs) so the ROM observes "no reset" = OFF.
// Reference value: VF == 0 after a logical op when the quirk is on (the same
// VF-reset family as shift_vf_reset), VF untouched when it is off (COSMAC VIP).
use chip8_core::Emulator;

fn run(op_hi: u8, op_lo: u8) -> (u8, u8) {
    let mut emu = Emulator::new();
    // d-5c: the default is now ON; these quirk-off cases pin it off explicitly.
    emu.quirks.logical_vf_reset = false;
    emu.v[1] = 0x0C;
    emu.v[2] = 0x03;
    emu.v[0xF] = 0x77; // must be overwritten (quirk on) or preserved (quirk off)
    emu.memory[0x200] = op_hi;
    emu.memory[0x201] = op_lo;
    emu.step();
    (emu.v[1], emu.v[0xF])
}

#[test]
fn or_8xy1_leaves_vx_alone_when_quirk_off() {
    let (vx, vf) = run(0x81, 0x21); // 8x12: V1 |= V2
    assert_eq!((vx, vf), (0x0F, 0x77), "quirk off: OR result, VF untouched");
}

#[test]
fn and_8xy2_leaves_vx_alone_when_quirk_off() {
    let (vx, vf) = run(0x81, 0x22); // 8x12: V1 &= V2
    assert_eq!(
        (vx, vf),
        (0x00, 0x77),
        "quirk off: AND result, VF untouched"
    );
}

#[test]
fn xor_8xy3_leaves_vx_alone_when_quirk_off() {
    let (vx, vf) = run(0x81, 0x23); // 8x12: V1 ^= V2
    assert_eq!(
        (vx, vf),
        (0x0F, 0x77),
        "quirk off: XOR result, VF untouched"
    );
}

#[test]
fn logical_ops_clear_vx_with_logical_vf_reset_on() {
    for lo in [0x21u8, 0x22, 0x23] {
        let mut emu = Emulator::new();
        emu.quirks.logical_vf_reset = true;
        emu.v[1] = 0x0C;
        emu.v[2] = 0x03;
        emu.v[0xF] = 0x77;
        emu.memory[0x200] = 0x81;
        emu.memory[0x201] = lo;
        emu.step();
        assert_eq!(
            emu.v[0xF], 0,
            "quirk on: 8xy{lo:#x} must clear VF (the suite's row-1 'ON' state)"
        );
    }
}

#[test]
fn logical_vf_reset_keeps_the_logical_result() {
    let mut emu = Emulator::new();
    emu.quirks.logical_vf_reset = true;
    emu.v[1] = 0x0C;
    emu.v[2] = 0x03;
    emu.memory[0x200] = 0x81;
    emu.memory[0x201] = 0x21; // 8x11: V1 |= V2
    emu.step();
    assert_eq!(
        emu.v[1], 0x0F,
        "the quirk must not change the logical result"
    );
    assert_eq!(emu.pc, 0x202, "pc advances by 2");
}
