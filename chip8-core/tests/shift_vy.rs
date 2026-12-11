//! 8XY6/8XYE shift VY into VX (the original CHIP-8 behaviour) — the semantics
//! danm8ku.8o relies on.
//!
//! Ground truth: the Danm8ku source (.git/openloop-ref/danm8ku.8o, the game's
//! own code): `player_position 5 15`, and update_player does
//! `load v1` / `v3 >>= v1` / `v2 >>= v0` / `sprite v2 v3 3`. The .8o assembler
//! compiles `v3 >>= v1` to a single `8316` (verified in roms/danm8ku.ch8 at
//! file offset 0x29c: `a2 8f f1 65 83 16 82 06 a2 aa d2 33`), so for the game
//! to draw the player where its data says, 8XY6 must mean v3 = v1 >> 1 —
//! VX = VY >> 1, the bit shifted out of VY becoming VF. With the classic
//! VX >>= 1 reading the player draws at stale-register garbage and the game
//! is unplayable (observed: no ship, no WASD motion). The flags/corax+ tests
//! cannot distinguish the two (every shift there has X == Y) and their
//! reference screens still match under this reading.

use chip8_core::Chip8;

/// Mirrors danm8ku's update_player draw sequence with the game's own data:
/// LD V3,6 (stale) / LD I,data / LD V0,V1 (5,15) / 8316 / 8206.
/// Expected: v3 = 15 >> 1 = 7, v2 = 5 >> 1 = 2, VF = LSB of the shifted VY.
#[test]
fn shift_right_vy_into_vx_danm8ku_player_position() {
    let rom: [u8; 14] = [
        0x63, 0x06, // LD V3, 6   (stale value; classic would give v3 = 3)
        0xA2, 0x0C, // LD I, 0x20C (data below)
        0xF1, 0x65, // LD V0, V1  (FX65: v0 = 5, v1 = 15)
        0x83, 0x16, // V3 >>= V1  (must give v3 = v1 >> 1 = 7)
        0x82, 0x06, // V2 >>= V0  (must give v2 = v0 >> 1 = 2)
        0x12, 0x0A, // JP self
        0x05, 0x0F, // data: player_position 5 15 (danm8ku.8o)
    ];
    let mut c = Chip8::new(&rom).expect("test ROM loads");
    for _ in 0..5 {
        c.step().expect("step succeeds");
    }
    let regs = c.regs();
    assert_eq!(
        regs[3], 7,
        "8316 with v1=15: v3 = v1 >> 1 = 7 (danm8ku player y)"
    );
    assert_eq!(
        regs[2], 2,
        "8206 with v0=5: v2 = v0 >> 1 = 2 (danm8ku player x)"
    );
    assert_eq!(regs[15], 1, "VF = LSB shifted out of VY (LSB of v0=5 is 1)");
}

/// The 8XYE mirror: v3 = v1 << 1, VF = MSB of VY.
#[test]
fn shift_left_vy_into_vx() {
    let rom: [u8; 8] = [
        0x63, 0x06, // LD V3, 6
        0x61, 0x45, // LD V1, 0x45 (69; MSB = 0)
        0x83, 0x1E, // V3 <<= V1  (must give v3 = 69 << 1 = 138)
        0x12, 0x08, // JP self
    ];
    let mut c = Chip8::new(&rom).expect("test ROM loads");
    for _ in 0..3 {
        c.step().expect("step succeeds");
    }
    let regs = c.regs();
    assert_eq!(regs[3], 138, "831E with v1=69: v3 = v1 << 1 = 138");
    assert_eq!(regs[15], 0, "VF = MSB of VY (69 >> 7 = 0)");
}
