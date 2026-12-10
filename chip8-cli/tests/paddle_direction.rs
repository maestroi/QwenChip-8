//! B3a-1 doc-pin: the paddle-direction comment in `src/tui.rs` must carry the
//! MEASURED direction — headless runs on `roms/br8kout.ch8` (2026-12-10) show
//! key 7 moves the paddle LEFT (x 30→26→…→2→wrap) and key 9 RIGHT
//! (30→34→…→62→wrap) — not the `roms/LICENSES.md` "paddle: A and D" claim
//! (hex A/D do nothing in this ROM). Expected values are the measured marker
//! strings `7=left` / `9=right`, so this test FAILS on the old comment that
//! attributes the direction to LICENSES.md.

use std::path::Path;

#[test]
fn tui_comment_pins_measured_paddle_direction() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tui.rs");
    let src = std::fs::read_to_string(&path).expect("read src/tui.rs");
    assert!(
        src.contains("7=left"),
        "tui.rs key_to_chip8 doc must state the measured direction 7=left (paddle); \
         none found — the old comment attributes it to roms/LICENSES.md"
    );
    assert!(
        src.contains("9=right"),
        "tui.rs key_to_chip8 doc must state the measured direction 9=right (paddle); \
         none found — the old comment attributes it to roms/LICENSES.md"
    );
}
