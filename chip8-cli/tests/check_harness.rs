//! The acceptance harness `./check.sh` (PLAN.md [checks]): a POSIX sh
//! dispatcher with one fail-closed target per ACCEPTANCE.md milestone.
//! These tests pin the dispatcher contract only (fast, no ROM runs):
//! `--list` prints the eight milestone targets and exits 0; anything else
//! fails closed. Ground: the [checks] item check — "`./check.sh --list`
//! prints the eight milestone targets and exits 0".

use std::process::Command;

fn check_sh() -> Command {
    // Cargo runs tests with the cwd at the crate root; check.sh lives one up.
    Command::new("../check.sh")
}

#[test]
fn list_prints_the_eight_milestone_targets_and_exits_zero() {
    let out = check_sh()
        .arg("--list")
        .output()
        .expect("check.sh must exist and be executable");
    assert!(
        out.status.code() == Some(0),
        "--list must exit 0, got {:?}",
        out.status.code()
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = stdout
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    let expected = ["m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8"];
    assert_eq!(
        lines, expected,
        "--list must print exactly the eight milestone targets, got: {stdout:?}"
    );
}

#[test]
fn unknown_target_fails_closed() {
    let out = check_sh()
        .arg("nosuchtarget")
        .output()
        .expect("check.sh runs");
    assert_ne!(
        out.status.code(),
        Some(0),
        "an unknown target must not exit 0 (fail closed)"
    );
}

#[test]
fn no_arguments_fails_closed_with_usage() {
    let out = check_sh().output().expect("check.sh runs");
    assert_ne!(
        out.status.code(),
        Some(0),
        "no arguments must not exit 0 (fail closed)"
    );
    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        combined.contains("target"),
        "usage must say what a target is, got: {combined:?}"
    );
}

#[test]
fn check_sh_is_posix_sh() {
    let text = std::fs::read_to_string("../check.sh").expect("check.sh exists");
    assert!(
        text.starts_with("#!/bin/sh"),
        "check.sh must be POSIX sh (#!/bin/sh), first line: {:?}",
        text.lines().next()
    );
}
