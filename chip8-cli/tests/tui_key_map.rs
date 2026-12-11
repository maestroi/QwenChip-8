//! TUI key-map contract: the EXACT COSMAC VIP layout (TICKETS T2, urgent
//! user bug 2026-12-11). TICKETS T2 is the reference: "keyboard 1 2 3 4 ->
//! hex 1 2 3 C, Q W E R -> 4 5 6 D, A S D F -> 7 8 9 E, Z X C V -> A 0 B F
//! (both lower and upper case) ... Use exactly this map (no digit keys, no
//! extra aliases)". Expected values are the ticket's documented map, not
//! this program's own output. Br8kout's paddle keys (hex 7/9) are typed
//! with A/D; Danm8ku's keys (hex 5/7/8/9) with W/A/S/D.

use chip8_cli::tui::key_from_byte;

/// Row 1: keyboard '1'-'4' -> hex keys 1, 2, 3, C.
#[test]
fn row_one_maps_to_one_two_three_c() {
    assert_eq!(
        key_from_byte(b'1'),
        Some(0x1),
        "'1' must map to hex key 1 (VIP row 1)"
    );
    assert_eq!(
        key_from_byte(b'2'),
        Some(0x2),
        "'2' must map to hex key 2 (VIP row 1)"
    );
    assert_eq!(
        key_from_byte(b'3'),
        Some(0x3),
        "'3' must map to hex key 3 (VIP row 1)"
    );
    assert_eq!(
        key_from_byte(b'4'),
        Some(0xC),
        "'4' must map to hex key C (VIP row 1)"
    );
}

/// Row 2: keyboard Q W E R -> hex keys 4, 5, 6, D.
#[test]
fn row_two_qwer_maps_to_456d() {
    assert_eq!(
        key_from_byte(b'q'),
        Some(0x4),
        "'q' must map to hex key 4 (VIP row 2)"
    );
    assert_eq!(
        key_from_byte(b'w'),
        Some(0x5),
        "'w' must map to hex key 5 (VIP row 2)"
    );
    assert_eq!(
        key_from_byte(b'e'),
        Some(0x6),
        "'e' must map to hex key 6 (VIP row 2)"
    );
    assert_eq!(
        key_from_byte(b'r'),
        Some(0xD),
        "'r' must map to hex key D (VIP row 2)"
    );
}

/// Row 3: keyboard A S D F -> hex keys 7, 8, 9, E. The Br8kout paddle is
/// hex 7/9, so 'a' = LEFT and 'd' = RIGHT (TICKETS T2).
#[test]
fn row_three_asdf_maps_to_789e() {
    assert_eq!(
        key_from_byte(b'a'),
        Some(0x7),
        "'a' must map to hex key 7 (VIP row 3; Br8kout paddle LEFT)"
    );
    assert_eq!(
        key_from_byte(b's'),
        Some(0x8),
        "'s' must map to hex key 8 (VIP row 3; Danm8ku down)"
    );
    assert_eq!(
        key_from_byte(b'd'),
        Some(0x9),
        "'d' must map to hex key 9 (VIP row 3; Br8kout paddle RIGHT)"
    );
    assert_eq!(
        key_from_byte(b'f'),
        Some(0xE),
        "'f' must map to hex key E (VIP row 3)"
    );
}

/// Row 4: keyboard Z X C V -> hex keys A, 0, B, F.
#[test]
fn row_four_zxcv_maps_to_a0bf() {
    assert_eq!(
        key_from_byte(b'z'),
        Some(0xA),
        "'z' must map to hex key A (VIP row 4)"
    );
    assert_eq!(
        key_from_byte(b'x'),
        Some(0x0),
        "'x' must map to hex key 0 (VIP row 4)"
    );
    assert_eq!(
        key_from_byte(b'c'),
        Some(0xB),
        "'c' must map to hex key B (VIP row 4)"
    );
    assert_eq!(
        key_from_byte(b'v'),
        Some(0xF),
        "'v' must map to hex key F (VIP row 4)"
    );
}

/// Both cases: uppercase maps identically to lowercase (TICKETS T2:
/// "both lower and upper case").
#[test]
fn upper_case_maps_identically() {
    assert_eq!(key_from_byte(b'Q'), Some(0x4), "'Q' must map like 'q'");
    assert_eq!(key_from_byte(b'W'), Some(0x5), "'W' must map like 'w'");
    assert_eq!(key_from_byte(b'E'), Some(0x6), "'E' must map like 'e'");
    assert_eq!(key_from_byte(b'R'), Some(0xD), "'R' must map like 'r'");
    assert_eq!(
        key_from_byte(b'A'),
        Some(0x7),
        "'A' must map like 'a' (Br8kout paddle LEFT)"
    );
    assert_eq!(key_from_byte(b'S'), Some(0x8), "'S' must map like 's'");
    assert_eq!(
        key_from_byte(b'D'),
        Some(0x9),
        "'D' must map like 'd' (Br8kout paddle RIGHT)"
    );
    assert_eq!(key_from_byte(b'F'), Some(0xE), "'F' must map like 'f'");
    assert_eq!(key_from_byte(b'Z'), Some(0xA), "'Z' must map like 'z'");
    assert_eq!(key_from_byte(b'X'), Some(0x0), "'X' must map like 'x'");
    assert_eq!(key_from_byte(b'C'), Some(0xB), "'C' must map like 'c'");
    assert_eq!(key_from_byte(b'V'), Some(0xF), "'V' must map like 'v'");
}

/// No digit keys: the VIP hex pad has no digits 0/5/6/7/8/9 as typed
/// characters — TICKETS T2 says "no digit keys". The old map's b'5' =>
/// Some(0x5), b'7' => Some(0x7), b'8' => Some(0x8), b'9' => Some(0x9) and
/// b'1'..b'4' -> 0..3 arms must all be gone.
#[test]
fn digit_keys_are_inert() {
    for d in *b"056789" {
        assert_eq!(
            key_from_byte(d),
            None,
            "typed digit {:?} must be inert (VIP map has no digit keys)",
            d as char
        );
    }
}

/// No extra aliases: the old b'a' => 0xA / b'd' => 0xD paddle aliases and
/// the b'r' => 0x7 alias are superseded by the exact map ('a' -> 0x7,
/// 'd' -> 0x9, 'r' -> 0xD) — asserted here so a stale alias cannot return
/// silently alongside the new map.
#[test]
fn no_stale_aliases() {
    assert_eq!(
        key_from_byte(b'a'),
        Some(0x7),
        "'a' is hex 7 (VIP), NOT the old 0xA alias"
    );
    assert_eq!(
        key_from_byte(b'd'),
        Some(0x9),
        "'d' is hex 9 (VIP), NOT the old 0xD alias"
    );
    assert_ne!(
        key_from_byte(b'r'),
        Some(0x7),
        "the old 'r' => 0x7 alias must be gone ('r' is hex D per VIP row 2)"
    );
}

/// Bytes outside the VIP keyboard stay inert (Esc is handled by the caller).
#[test]
fn unrelated_bytes_are_inert() {
    for b in *b"tgh\n " {
        assert_eq!(
            key_from_byte(b),
            None,
            "byte {:?} must map to None",
            b as char
        );
    }
}
