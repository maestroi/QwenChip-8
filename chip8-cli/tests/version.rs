//! Gate prerequisite 1 (WS1b): the built chip8-cli binary prints
//! `chip8-cli 0.1.0` (the documented workspace version, PLAN.md / GOAL.md).
//! Runs via CARGO_BIN_EXE, so cargo builds the binary for this test target.

#[test]
fn cli_prints_chip8_cli_version() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .output()
        .expect("failed to run chip8-cli");
    assert!(
        out.status.success(),
        "chip8-cli exited with {:?}",
        out.status
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        stdout.trim(),
        "chip8-cli 0.1.0",
        "chip8-cli stdout was {stdout:?}, expected `chip8-cli 0.1.0`"
    );
}
