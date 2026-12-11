//! PLAN.md [M3]: the br8kout acceptance area must state ONE observable
//! behaviour and none demands the unsourcable. The 2026-12-11 ruling
//! (ACCEPTANCE.md M3, QA-verified against the ROM, chip8Archive programs.json
//! and the reference gif) drops GOAL success #1's "the score changes" —
//! br8kout has no score display. These tests pin that GOAL.md, ACCEPTANCE.md
//! and the check.sh m3 target agree on the observable behaviour:
//! paddle slides with A/D, ball bounces, bricks disappear when hit, brisk
//! motion at 7 instructions per frame. Item check:
//! `./check.sh m3 && ! grep -q 'score changes' GOAL.md`.

use std::path::Path;

/// Read a repo-root file (cargo runs tests with cwd at the crate root).
fn repo_file(rel: &str) -> String {
    let p = Path::new("..").join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{} must exist: {e}", p.display()))
}

fn goal_success_item_1() -> String {
    let goal = repo_file("GOAL.md");
    // "## Success looks like" section, numbered item 1.
    let section = goal
        .split("## Success looks like")
        .nth(1)
        .expect("GOAL.md must have a '## Success looks like' section");
    section
        .lines()
        .find(|l| l.trim_start().starts_with("1."))
        .expect("success item 1 must exist")
        .to_string()
}

#[test]
fn goal_success_1_drops_the_score_and_names_the_behaviour() {
    let item = goal_success_item_1();
    let lower = item.to_lowercase();
    assert!(
        !lower.contains("score changes"),
        "GOAL success #1 must not demand the unsourcable 'score changes' \
         (ruled 2026-12-11: br8kout has no score display), got: {item}"
    );
    for phrase in [
        "paddle slides with A and D",
        "ball bounces",
        "bricks disappear when hit",
        "brisk",
        "7 instructions per frame",
    ] {
        assert!(
            item.contains(phrase),
            "GOAL success #1 must name the observable behaviour {phrase:?}, got: {item}"
        );
    }
}

#[test]
fn acceptance_m3_states_the_same_behaviour() {
    let acc = repo_file("ACCEPTANCE.md");
    let m3 = acc
        .split("M3:")
        .nth(1)
        .and_then(|rest| rest.split("M4:").next())
        .expect("ACCEPTANCE.md must carry an M3 entry");
    for phrase in ["paddle", "A/D", "ball bounces", "bricks", "brisk"] {
        assert!(
            m3.contains(phrase),
            "ACCEPTANCE M3 must state the observable behaviour {phrase:?}, got: {m3}"
        );
    }
}

#[test]
fn check_sh_m3_target_never_demands_a_score() {
    let check_sh = repo_file("check.sh");
    let m3 = check_sh
        .split("m3)")
        .nth(1)
        .and_then(|rest| rest.split("m4)").next())
        .expect("check.sh must carry an m3 target");
    assert!(
        !m3.to_lowercase().contains("score"),
        "check.sh m3 must not demand a score, got: {m3}"
    );
}
