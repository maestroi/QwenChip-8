// 2.12c-iii-d-4pre-1: the shift_vy_into_vx quirk field exists with default OFF.
// (Behaviour — 8xy6/8xyE shifting Vy into Vx — lands in d-4b; this file only
// pins the field's existence and default, per NOTES iii-c: shift_vf_reset is
// the wrong dimension.)
use chip8_core::Emulator;

#[test]
fn shift_vy_into_vx_defaults_off() {
    let emu = Emulator::new();
    assert!(
        !emu.quirks.shift_vy_into_vx,
        "shift_vy_into_vx must default to false (5-quirks result row 5)"
    );
}

#[test]
fn shift_vy_into_vx_is_settable() {
    let mut emu = Emulator::new();
    emu.quirks.shift_vy_into_vx = true;
    assert!(emu.quirks.shift_vy_into_vx);
}
