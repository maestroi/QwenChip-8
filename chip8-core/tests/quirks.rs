//! WS4 gate tests: `Quirks` exists with `Default` (placeholder: all flags off,
//! real defaults chosen in Phase 4 / D1) and is accepted by `Machine::new`.

use chip8_core::machine::Machine;
use chip8_core::quirks::Quirks;

#[test]
fn default_quirks_are_all_off() {
    let q = Quirks::default();
    assert!(!q.shift, "shift placeholder must be off");
    assert!(!q.load_store_inc, "load_store_inc placeholder must be off");
    assert!(!q.jump_offset, "jump_offset placeholder must be off");
    assert!(!q.vf_reset, "vf_reset placeholder must be off");
    assert!(!q.wrap_clip, "wrap_clip placeholder must be off");
}

#[test]
fn machine_new_accepts_default_quirks() {
    let m = Machine::new(&[0x00, 0xE0], Quirks::default());
    assert_eq!(
        m.quirks(),
        Quirks::default(),
        "machine keeps the quirks it was given"
    );
}
