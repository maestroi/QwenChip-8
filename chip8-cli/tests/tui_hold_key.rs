//! TUI held-key release scheduling (deterministic leg).
//! Diagnosis (2026-12-11 [ux] M6 report, NOTES.md): each stdin byte in
//! tui.rs scheduled its own release 8 frames later and a re-press never
//! cancelled the pending release, so a held/repeated key toggled off every
//! 8 frames — TUI key-7 moved LEFT in jerky steps with stalls while the
//! headless ground truth (hold 7 -> paddle x58-63, RIGHT) shows a held key
//! keeps the paddle moving. Ground truth for the fix: while repeats of a
//! held key keep arriving, the key must stay DOWN; its release is due only
//! KEY_TAP_FRAMES (8) after the LAST press. Expected values come from that
//! documented diagnosis + headless behaviour, not from this program's output.

use chip8_cli::tui::PendingReleases;

const TAP_FRAMES: u32 = 8; // tui.rs KEY_TAP_FRAMES

/// A held key re-pressed 4 frames later must still be down at frame 8:
/// the re-press reschedules the release to 4+8=12. The old scheduling
/// released the key at frame 8 (the first press's due frame) — the bug.
#[test]
fn repress_cancels_pending_release() {
    let mut sched = PendingReleases::new();
    sched.press(0, 0x7); // key held, first byte
    sched.press(4, 0x7); // held-key repeat 4 frames later
    let due8 = sched.take_due(8);
    assert!(
        !due8.contains(&0x7),
        "key 7 released at frame 8 despite the re-press at frame 4 \
         (held keys toggle off every 8 frames); due at 8: {:?}",
        due8
    );
    let due11 = sched.take_due(11);
    assert!(
        !due11.contains(&0x7),
        "key 7 released at frame 11, before the rescheduled due frame 12; due: {:?}",
        due11
    );
    assert_eq!(
        sched.take_due(12),
        vec![0x7],
        "the re-press at frame 4 must release key 7 at frame 4+8=12"
    );
}

/// Cancelling one key's pending release must not disturb another key's:
/// press 7 at 0, press 9 at 2, re-press 7 at 4 — the re-press reschedules
/// key 7 (due 12) without touching key 9 (due 10). On the old scheduling
/// key 7 was still released at frame 8 (the uncancelled first release).
#[test]
fn repress_does_not_disturb_other_keys() {
    let mut sched = PendingReleases::new();
    sched.press(0, 0x7);
    sched.press(2, 0x9);
    sched.press(4, 0x7);
    let due8 = sched.take_due(8);
    assert!(
        !due8.contains(&0x7),
        "key 7 released at frame 8 despite the re-press at frame 4; due: {:?}",
        due8
    );
    assert_eq!(
        sched.take_due(10),
        vec![0x9],
        "key 9's release at 2+8=10 must be untouched by key 7's re-press"
    );
    assert_eq!(
        sched.take_due(12),
        vec![0x7],
        "key 7 due at the rescheduled 4+8=12"
    );
}

/// Unchanged contract: a single tap releases exactly 8 frames after its
/// press (the KEY_TAP_FRAMES behaviour the existing paddle tests prove).
#[test]
fn single_tap_releases_after_eight_frames() {
    let mut sched = PendingReleases::new();
    sched.press(0, 0x9);
    assert!(
        sched.take_due(TAP_FRAMES - 1).is_empty(),
        "a single tap must not release before frame 8"
    );
    assert_eq!(
        sched.take_due(TAP_FRAMES),
        vec![0x9],
        "single tap due at frame 8"
    );
}
