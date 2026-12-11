//! Ground-truth test for the narrow-width ROM list (PLAN.md fix item "List
//! is unreadable at narrow widths"). Drives the real binary in tmux at
//! 100x40 through checks/narrow_list.py and requires exit 0: the footer hint
//! whole at column 0, no stray fragment rows from wrapped lines, and every
//! description intact or cleanly elided.
//!
//! Against the old draw_list (lines of up to 106 chars printed at column 2
//! in a 100-col terminal) the script fails with its real message —
//! mid-sentence truncation plus the wrapped fragment garbling the footer —
//! so this test fails on values, not on a compile error.

use std::process::Command;

#[test]
fn list_is_readable_at_100_cols() {
    let out = Command::new("python3")
        .arg("../checks/narrow_list.py")
        .output()
        .expect("python3 must run the narrow-list check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "the 100x40 rendered list must be readable, got: {text}"
    );
}
