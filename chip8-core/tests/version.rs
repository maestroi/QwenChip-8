//! WS1a: the core crate exposes its version, matching the workspace version
//! documented in PLAN.md / GOAL.md (0.1.0).

#[test]
fn version_matches_documented_workspace_version() {
    assert_eq!(chip8_core::VERSION, "0.1.0");
}
