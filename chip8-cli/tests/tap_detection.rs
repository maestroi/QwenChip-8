//! Ground-truth test for the tap check's paddle-detection logic (PLAN.md
//! fix item "TUI holds keys forever"). checks/tui_tap.py reconstructs the
//! paddle from the drawn bottom row; when the ball momentarily sits beside
//! the paddle the row holds a 7-block run and a single-sample read misreports
//! the paddle position (observed: a clean 'd' tap scored as "kept sliding",
//! (34, 39) -> (33, 38), on the fixed binary). The detection must be a
//! stability filter: transient misreads are dropped, a run that keeps
//! changing (a held key) never stabilises.
//!
//! `python3 checks/tui_tap.py --self-test` runs the detection logic against
//! synthetic frames with documented expected outcomes; exit 0 = all pass.
//! Against the old single-sample detection there is no self-test mode at all,
//! so this test fails on the pre-fix script rather than on a compile error.

use std::process::Command;

#[test]
fn paddle_detection_self_test_passes() {
    let out = Command::new("python3")
        .arg("../checks/tui_tap.py")
        .arg("--self-test")
        .output()
        .expect("python3 must run the tap-detection self-test");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "the paddle-detection self-test must pass, got: {text}"
    );
    assert!(
        text.contains("tap self-test ok"),
        "the self-test must report success, got: {text}"
    );
}
