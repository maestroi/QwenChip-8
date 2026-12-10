//! Scaffold gate: the chip8-cli binary must exist and must not fake success.
//! Invoked with no ROM it has to fail with a usage message — exit 0 with no
//! output would let a broken pipeline report a run that never happened.

use std::process::Command;

#[test]
fn cli_without_rom_fails_with_usage() {
    let exe = env!("CARGO_BIN_EXE_chip8-cli");
    let out = Command::new(exe).output().expect("failed to run chip8-cli");
    assert!(
        !out.status.success(),
        "chip8-cli with no ROM must not exit 0 (got success)"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("usage:"),
        "expected a usage message on stderr, got: {stderr:?}"
    );
}
