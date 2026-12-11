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

/// Typed '9' must map to CHIP-8 key 0x9 — the other documented paddle key
/// (roms/LICENSES.md: "hex keys 7 and 9"; headless ground truth: hold 9 ->
/// paddle x2-7, the opposite side from hold 7 -> x58-63).
#[test]
fn typed_nine_maps_to_chip8_key_nine() {
    assert_eq!(
        key_from_byte(b'9'),
        Some(0x9),
        "typed '9' must map to CHIP-8 key 0x9 (documented paddle key)"
    );
}

/// Danm8ku's own posttitle waits on keys 5/7/8/9 (chip8Archive danm8ku.8o,
/// read as reference data; the 2026-12-11 ux report measured digits '5'/'8'
/// inert in the TUI). Typed '5' must map to CHIP-8 key 0x5.
#[test]
fn typed_five_maps_to_chip8_key_five() {
    assert_eq!(
        key_from_byte(b'5'),
        Some(0x5),
        "typed '5' must map to CHIP-8 key 0x5 (Danm8ku control digit)"
    );
}

/// Same for typed '8' -> CHIP-8 key 0x8 (Danm8ku control digit; 'w'/'s'
/// aliases must be kept alongside).
#[test]
fn typed_eight_maps_to_chip8_key_eight() {
    assert_eq!(
        key_from_byte(b'8'),
        Some(0x8),
        "typed '8' must map to CHIP-8 key 0x8 (Danm8ku control digit)"
    );
}

/// The 'w'/'s' hex-keypad aliases for keys 0x5/0x8 must be kept when the
/// digit arms land (fix item: keeping 'w'/'s').
#[test]
fn w_and_s_aliases_still_map() {
    assert_eq!(
        key_from_byte(b'w'),
        Some(0x5),
        "'w' alias for 0x5 must be kept"
    );
    assert_eq!(
        key_from_byte(b's'),
        Some(0x8),
        "'s' alias for 0x8 must be kept"
    );
}
