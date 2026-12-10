//! Gate prerequisite 1 (WS1b): the workspace must build a `chip8-cli` binary
//! whose stdout is `chip8-cli 0.1.0` (version from chip8-cli/Cargo.toml, the
//! documented workspace version in PLAN.md / GOAL.md).
//!
//! This test lives in chip8-core on purpose: before the increment, chip8-cli is
//! not a workspace member, so a test under chip8-cli/tests/ is never compiled or
//! run (QA rejection 2026-12-10: "PASS on the code from before this change").
//! Here it compiles on the old code and FAILS at runtime: the binary does not
//! exist, so the assertion below is red until the package is added.

use std::path::Path;
use std::process::Command;

fn cli_bin() -> std::path::PathBuf {
    // Workspace root target dir, relative to this crate's manifest dir.
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/debug/chip8-cli")
}

#[test]
fn cli_binary_prints_chip8_cli_version() {
    let bin = cli_bin();
    assert!(
        bin.exists(),
        "chip8-cli binary not built at {} — the chip8-cli package is missing from the workspace",
        bin.display()
    );
    let out = Command::new(&bin)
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
