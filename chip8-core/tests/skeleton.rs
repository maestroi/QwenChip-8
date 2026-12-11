//! Skeleton ground-truth tests for chip8-core.
//!
//! Expected values are the documented CHIP-8 semantics from the references in
//! REFERENCES.md (write-a-chip-8-emulator guide + Timendus suite README,
//! both mirrored read-only under .git/openloop-ref/), NOT from this program's
//! own output.

use chip8_core::cpu::Cpu;
use chip8_core::quirks::Quirks;

/// 00E0 clears the display; DXYN draws the sprite byte at (Vx, Vy).
/// Documented: suite README "CHIP-8 splash screen" (00E0, 6xNN, ANNN, DXYN)
/// and write-a-chip-8-emulator "DXYN: Display".
#[test]
fn opcode_00e0_clears_display() {
    // ROM loaded at 0x200:
    //   0x200: 60 00   V0 = 0      (x)
    //   0x202: 61 00   V1 = 0      (y)
    //   0x204: A2 0A   I  = 0x20A  (sprite data below)
    //   0x206: D0 11   draw 1 row of sprite at (0,0)
    //   0x208: 00 E0   clear
    //   0x20A: FF      sprite row
    let rom = [
        0x60, 0x00, 0x61, 0x00, 0xA2, 0x0A, 0xD0, 0x11, 0x00, 0xE0, 0xFF,
    ];
    let mut cpu = Cpu::new(&rom, Quirks::game_defaults());
    for _ in 0..4 {
        cpu.step();
    }
    let fb = cpu.framebuffer();
    assert!(fb[0][0] && fb[0][7], "DXYN must draw the 0xFF sprite row");
    assert!(!fb[0][8], "one-byte sprite: column 8 stays off");
    cpu.step(); // 00E0
    assert!(
        !cpu.framebuffer().iter().flatten().any(|&p| p),
        "00E0 clears the display"
    );
}

/// 8XY6 default (VIP, shift quirk off): VX = VY, then shift VX right,
/// VF = bit shifted out. Documented: write-a-chip-8-emulator "8XY6 and 8XYE".
#[test]
fn opcode_8xy6_shifts_vy_into_vx() {
    // 0x200: 60 03   V0 = 3
    // 0x202: 61 02   V1 = 2
    // 0x204: 80 16   V0 >>= 1 via VY=V0? no: X=0,Y=1 -> V0 = V1 = 2, shift -> 1, VF = 0
    let rom = [0x60, 0x03, 0x61, 0x02, 0x80, 0x16];
    let mut cpu = Cpu::new(&rom, Quirks::game_defaults());
    cpu.step();
    cpu.step();
    cpu.step();
    let v = cpu.regs();
    assert_eq!(v[0], 1, "VIP: V0 takes V1 (=2), shifted right once -> 1");
    assert_eq!(v[0xF], 0, "VF = bit shifted out of 2 (LSB of 2 = 0)");
    assert_eq!(v[1], 2, "VY is not affected");
}

/// ANNN sets the index register. Documented: write-a-chip-8-emulator "ANNN".
#[test]
fn opcode_annn_sets_index() {
    let rom = [0xA2, 0x11];
    let mut cpu = Cpu::new(&rom, Quirks::game_defaults());
    cpu.step();
    assert_eq!(cpu.i(), 0x211);
}

/// 2NNN calls the subroutine at NNN. Documented: write-a-chip-8-emulator.
#[test]
fn opcode_2nnn_jumps_and_00ee_returns() {
    // 0x200: 22 06   call 0x206
    // 0x202: 70 01   V0 += 1 (return lands here)
    // 0x204: 00 00   padding
    // 0x206: 60 05   V0 = 5
    // 0x208: 00 EE   return
    let rom = [0x22, 0x06, 0x70, 0x01, 0x00, 0x00, 0x60, 0x05, 0x00, 0xEE];
    let mut cpu = Cpu::new(&rom, Quirks::game_defaults());
    cpu.step(); // call -> PC = 0x206
    assert_eq!(cpu.pc(), 0x206);
    cpu.step(); // V0 = 5
    assert_eq!(cpu.regs()[0], 5);
    cpu.step(); // 00EE -> back to 0x202
    assert_eq!(cpu.pc(), 0x202);
    cpu.step(); // 7001: V0 += 1 -> 6
    assert_eq!(cpu.regs()[0], 6);
}

/// Timers decrement once per 16 ms (~60 Hz). Documented: GOAL.md constraint
/// "About 60 Hz timers"; Fx15 sets delay timer from VX.
#[test]
fn timers_decrement_at_60hz() {
    // 0x200: 60 0A   V0 = 10
    // 0x202: F0 15   delay timer = V0
    let rom = [0x60, 0x0A, 0xF0, 0x15];
    let mut cpu = Cpu::new(&rom, Quirks::game_defaults());
    cpu.step();
    cpu.step();
    assert_eq!(cpu.delay_timer(), 10);
    cpu.tick(48); // three 16 ms timer ticks
    assert_eq!(
        cpu.delay_timer(),
        7,
        "delay timer decrements once per 16 ms"
    );
}

/// Fx18 sets the sound timer; beep flag is observable while it runs.
#[test]
fn opcode_fx18_sets_beep_flag() {
    // 0x200: 60 02   V0 = 2
    // 0x202: F0 18   sound timer = V0
    let rom = [0x60, 0x02, 0xF0, 0x18];
    let mut cpu = Cpu::new(&rom, Quirks::game_defaults());
    cpu.step();
    cpu.step();
    assert!(cpu.beep(), "Fx18 starts the sound timer => beep flag on");
    cpu.tick(48); // sound timer runs down to 0
    assert!(!cpu.beep(), "beep stops when the sound timer hits 0");
}

/// Chosen defaults (GOAL.md: "defaults that make the games in roms/ play
/// correctly"; documented in quirks.rs): VIP shift (off), VIP load/store
/// increment (on: danm8ku's title grid needs it, see danm8ku_title.rs),
/// VIP BNNN (off), VIP vF reset (on), clip not wrap.
#[test]
fn quirks_game_defaults_are_documented() {
    let q = Quirks::game_defaults();
    assert!(!q.shift, "shift off = VIP: VX = VY then shift");
    assert!(
        q.load_store_inc,
        "load/store increment on = VIP: I advances"
    );
    assert!(!q.jump_offset, "BNNN uses V0 (VIP), not VX");
    assert!(q.vf_reset, "8xy1/2/3 reset VF (VIP)");
    assert!(q.clip, "sprites clip at the screen edge");
    assert!(!q.wrap);
}
