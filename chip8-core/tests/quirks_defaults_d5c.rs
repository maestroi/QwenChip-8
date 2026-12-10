//! 2.12c-iii-d-5c: the 5-quirks result screen demands two more default flips.
//! Reference values (not invented here): the suite's documented result screen
//! quirks.png reports row 1 "vf" = ON (logical_vf_reset, NOTES d-1: flip drops
//! the sampled diff 70 -> 56) and row 5 "shift" = ON as Vy-into-Vx (NOTES
//! iii-c: shift_vf_reset is the wrong dimension), per the d-5a-ii flip list.
use chip8_core::Emulator;

#[test]
fn logical_vf_reset_defaults_on() {
    let emu = Emulator::new();
    assert!(
        emu.quirks.logical_vf_reset,
        "row 1 'vf' of the 5-quirks result screen is ON (quirks.png)"
    );
}

#[test]
fn shift_vy_into_vx_defaults_on() {
    let emu = Emulator::new();
    assert!(
        emu.quirks.shift_vy_into_vx,
        "row 5 'shift' of the 5-quirks result screen is ON as Vy-into-Vx (quirks.png)"
    );
}
