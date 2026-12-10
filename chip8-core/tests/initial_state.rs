// Increment 1.3: Emulator::new() must start in the documented CHIP-8 initial state.
// Expected values are the spec-documented ones (pc starts at 0x200, COSMAC VIP
// behaviour defaults), not values invented here.
use chip8_core::{Emulator, Quirks};

#[test]
fn initial_state_matches_spec() {
    let e = Emulator::new();
    // Program counter starts at 0x200 (documented CHIP-8 entry point).
    assert_eq!(e.pc, 0x200);
    // Everything else starts zeroed/cleared.
    // Everything zeroed except the fontset at 0x050..0x0A0 (increment 1.5).
    assert!(e.memory[..0x050].iter().all(|&b| b == 0));
    assert!(e.memory[0x0A0..].iter().all(|&b| b == 0));
    assert!(e.display.iter().all(|&on| !on));
    assert!(e.v.iter().all(|&b| b == 0));
    assert_eq!(e.i, 0);
    assert_eq!(e.sp, 0);
    assert!(e.stack.iter().all(|&a| a == 0));
    assert_eq!(e.dt, 0);
    assert_eq!(e.st, 0);
    assert!(e.keys.iter().all(|&down| !down));
    assert!(!e.sound);
}

#[test]
fn quirks_defaults_are_original_vip_behaviour() {
    let q = Emulator::new().quirks;
    // COSMAC VIP base behaviour, plus the 5-quirks result screen's "mem" row
    // (PLAN 2.12c-iii-d-2): load/store advances I by default (SCHIP).
    assert_eq!(q, Quirks::default());
    // Timendus suite defaults (PLAN 2.12c-iii-d-3): draws clip at edges.
    assert!(!q.wrap);
    assert!(!q.shift_vf_reset);
    assert!(q.load_store_inc_i);
    assert!(!q.jump_offset);
    // 5-quirks result screen (PLAN 2.12c-iii-d-5c): row 1 "vf" and row 5
    // "shift" are ON (quirks.png, per NOTES d-5a-ii flip list).
    assert!(q.logical_vf_reset);
    assert!(q.shift_vy_into_vx);
}
