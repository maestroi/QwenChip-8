// Integration test for the chip8-cli scaffold: arg parsing + usage output.
// Flags asserted here are the documented contract (TOOLS.md / PLAN.md 1.10).
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(args)
        .output()
        .expect("failed to execute chip8-cli")
}

#[test]
fn help_prints_usage_and_exits_zero() {
    let out = run(&["--help"]);
    assert!(
        out.status.success(),
        "--help should exit 0, got {:?}",
        out.status.code()
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("usage"), "missing usage line: {text}");
    for flag in ["--frames", "--screenshot", "--tui", "--input"] {
        assert!(
            text.contains(flag),
            "usage missing documented flag {flag}: {text}"
        );
    }
}

#[test]
fn no_args_prints_usage_and_fails() {
    let out = run(&[]);
    assert!(
        !out.status.success(),
        "bare invocation must fail, got exit 0"
    );
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(text.contains("usage"), "no usage printed: {text}");
}
