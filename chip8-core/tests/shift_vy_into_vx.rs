// 2.12c-iii-d-4a: the shift Vy-into-Vx quirk — 5-quirks result row 5 ("shift").
// NOTES 2.12c-iii-c: our 8xy6/8xyE arms ALWAYS shift Vx into Vx, so the ROM
// reports "X into X" (row 5 ON) while the suite's documented screen reports the
// Vy-into-Vx dimension (ref OFF). shift_vf_reset (VF=0 vs LSB) is the wrong
// dimension (NOTES iii-c). Semantics pinned here (d-5 flips the default; this
// increment only wires the flag, default stays false): with the quirk ON,
// 8xy6/8xyE shift Vy into Vx (Vx = Vy>>1 / Vy<<1) and leave VF untouched.
use chip8_core::Emulator;

/// Run 0x8126 (8x16, x=1 y=2) with the quirk set; returns (V1, V2, VF).
fn shr_vx_vy(quirk: bool) -> (u8, u8, u8) {
    let mut emu = Emulator::new();
    emu.quirks.shift_vy_into_vx = quirk;
    emu.v[1] = 0x05;
    emu.v[2] = 0x8A;
    emu.v[0xF] = 0x77;
    emu.memory[0x200] = 0x81;
    emu.memory[0x201] = 0x26;
    emu.step();
    (emu.v[1], emu.v[2], emu.v[0xF])
}

#[test]
fn shr_8xy6_shifts_vy_into_vx_when_quirk_on() {
    let (vx, vy, vf) = shr_vx_vy(true);
    assert_eq!(
        (vx, vy, vf),
        (0x45, 0x8A, 0x77),
        "quirk ON: V1 = V2 >> 1, V2 and VF untouched"
    );
}

#[test]
fn shl_8xye_shifts_vy_into_vx_when_quirk_on() {
    let mut emu = Emulator::new();
    emu.quirks.shift_vy_into_vx = true;
    emu.v[1] = 0x05;
    emu.v[2] = 0xC3;
    emu.v[0xF] = 0x77;
    emu.memory[0x200] = 0x81;
    emu.memory[0x201] = 0x2E; // 8x1E: x=1, y=2
    emu.step();
    assert_eq!(
        (emu.v[1], emu.v[2], emu.v[0xF]),
        (0x86, 0xC3, 0x77),
        "quirk ON: V1 = V2 << 1, V2 and VF untouched"
    );
}

#[test]
fn shl_8xye_leaves_vf_untouched_when_y_is_vf() {
    // 8x1E with y=F: the source IS VF; VF must stay untouched.
    let mut emu = Emulator::new();
    emu.quirks.shift_vy_into_vx = true;
    emu.v[1] = 0x05;
    emu.v[0xF] = 0x8A;
    emu.memory[0x200] = 0x81;
    emu.memory[0x201] = 0xFE;
    emu.step();
    assert_eq!(
        (emu.v[1], emu.v[0xF]),
        (0x14, 0x8A),
        "quirk ON: V1 = VF << 1, VF untouched even when VF is the source"
    );
}

#[test]
fn shr_8xy6_keeps_shifting_vx_into_vx_when_quirk_off() {
    // Default-OFF regression pin (passes pre-wiring too): old VIP behaviour.
    let (vx, vy, vf) = shr_vx_vy(false);
    assert_eq!(
        (vx, vy, vf),
        (0x02, 0x8A, 0x01),
        "quirk OFF: V1 = V1 >> 1, VF = old LSB (4-flags golden pins this)"
    );
}
