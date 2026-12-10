//! Emulator quirks (ARCHITECTURE.md: `Quirks { shift, load_store_inc,
//! jump_offset, vf_reset, wrap }`). Thin slice per PLAN.md Phase 0a: the
//! fields only. `Quirks::test_suite_defaults()` and the semantics each flag
//! drives land with the Phase 1 quirks increment (values confirmed against
//! `roms/5-quirks.ch8` in Phase 3 — DIRECTION.md parks that deep-dive).

/// Per-flag behavioural variants of the CHIP-8 opcode set.
///
/// Default is all-off = legacy/original behaviour. The Timendus test-suite
/// recommended configuration is a separate constructor (`test_suite_defaults`,
/// Phase 1) — do not conflate the two.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Quirks {
    /// 8XY6/8XYE shift VX instead of the legacy "shift VY into VX".
    pub shift: bool,
    /// FX55/FX65 leave I incremented (original CHIP-8 / CHIP-48 behaviour).
    pub load_store_inc: bool,
    /// BNNN jumps to NNN + V0 instead of the legacy NNN only.
    pub jump_offset: bool,
    /// VF is reset to 0 after draw collisions (some platforms).
    pub vf_reset: bool,
    /// DXYN wraps around the screen edges instead of clipping.
    pub wrap: bool,
}
