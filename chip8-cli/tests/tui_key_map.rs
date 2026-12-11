//! TUI paddle-key contract (deterministic leg). roms/LICENSES.md documents
//! the Br8kout/Danm8ku paddle as the hex keys "7 and 9", and the headless
//! ground truth (keys.txt + the 2026-12-11 ux probe) measured that CHIP-8
//! key 0x7 moves the paddle. Typing '7' in the TUI must therefore map to
//! CHIP-8 key 0x7, and the pre-existing 'r' alias for 0x7 must be kept.
//! Expected values come from the documented paddle contract, not own output.

use chip8_cli::tui::key_from_byte;

/// Typed '7' must map to CHIP-8 key 0x7 — the documented paddle key.
#[test]
fn typed_seven_maps_to_chip8_key_seven() {
    assert_eq!(
        key_from_byte(b'7'),
        Some(0x7),
        "typed '7' must map to CHIP-8 key 0x7 (documented paddle key)"
    );
}

/// The pre-existing 'r' alias for key 0x7 must be kept (tui.rs had it
/// before; the fix must not drop it).
#[test]
fn r_alias_still_maps_to_chip8_key_seven() {
    assert_eq!(
        key_from_byte(b'r'),
        Some(0x7),
        "the pre-existing 'r' alias for key 0x7 must be kept"
    );
}
