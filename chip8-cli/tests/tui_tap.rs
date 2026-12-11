//! Ground-truth test for the key-tap behaviour (PLAN.md fix item "TUI holds
//! keys forever"). Drives the real binary on a pty through checks/tui_tap.py
//! and requires exit 0: a single 'd' tap in br8kout nudges the 6px paddle
//! then holds it still (no continued slide with zero input), and the
//! 6-keypad view keeps animating after a tap.
//!
//! Against the old play_game (set_key down on press, no release — terminals
//! send none) the script fails with its real message: the paddle keeps
//! sliding / the 6-keypad view freezes — so this test fails on values, not
//! on a compile error.

use std::process::Command;

#[test]
fn a_single_tap_nudges_and_stops() {
    let out = Command::new("python3")
        .arg("../checks/tui_tap.py")
        .output()
        .expect("python3 must run the tap check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "a tap must nudge and stop, and the 6-keypad must respond, got: {text}"
    );
}
