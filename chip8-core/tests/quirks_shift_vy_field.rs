// 2.12c-iii-d-4pre-1: the shift_vy_into_vx quirk field exists. Re-pinned by
// d-5c: default is now ON (5-quirks result row 5 "shift", per NOTES iii-c:
// shift_vf_reset is the wrong dimension). Behaviour wired in d-4b.
use chip8_core::Emulator;

#[test]
fn shift_vy_into_vx_defaults_on() {
    let emu = Emulator::new();
    assert!(
        emu.quirks.shift_vy_into_vx,
        "shift_vy_into_vx must default to true since d-5c (5-quirks result row 5)"
    );
}

#[test]
fn shift_vy_into_vx_is_settable() {
    let mut emu = Emulator::new();
    emu.quirks.shift_vy_into_vx = true;
    assert!(emu.quirks.shift_vy_into_vx);
}
