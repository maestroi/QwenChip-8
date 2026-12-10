//! fix: `chip8-cli --help` (or `-h`) prints usage and exits 0 (PLAN.md CLI item).
//! Current defect: `--help` is parsed as a positional ROM path, so the run dies
//! with "chip8-cli: missing --frames N" and exit 1.

use std::process::Command;

fn run_help(flag: &str) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .arg(flag)
        .output()
        .expect("failed to run chip8-cli");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn help_flag_prints_usage_and_exits_zero() {
    let (ok, stdout, stderr) = run_help("--help");
    assert!(
        ok,
        "`chip8-cli --help` exited non-zero (stderr: {stderr:?})"
    );
    for token in ["--frames", "--screenshot", "--input", "--tui", "ROM"] {
        assert!(
            stdout.contains(token),
            "usage text missing {token:?}: stdout was {stdout:?}"
        );
    }
}

#[test]
fn short_h_flag_prints_usage_and_exits_zero() {
    let (ok, stdout, stderr) = run_help("-h");
    assert!(ok, "`chip8-cli -h` exited non-zero (stderr: {stderr:?})");
    assert!(
        stdout.contains("--frames"),
        "usage text missing --frames: stdout was {stdout:?}"
    );
}
