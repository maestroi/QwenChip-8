//! Quirk toggle flags (WS4 stub). Placeholder: all flags off; the real
//! defaults (shift, load/store increment, jump-with-offset, vF reset,
//! wrap/clip) are chosen and documented in Phase 4 (D1) with evidence from
//! the games in `roms/` and the Timendus suite.

/// Configurable CHIP-8 behavior differences; every flag defaults to off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Quirks {
    /// `8XY6`/`8XYE` shift VY into VX (CHIP-8) instead of VX into VF.
    pub shift: bool,
    /// `FX55`/`FX65` leave I unchanged instead of incrementing it.
    pub load_store_inc: bool,
    /// `BNNN` uses the jump-with-offset base (V0+NNN vs V0-relative).
    pub jump_offset: bool,
    /// Logic ops reset VF to 0 instead of leaving it untouched.
    pub vf_reset: bool,
    /// Drawing wraps around the screen instead of clipping at the edges.
    pub wrap_clip: bool,
}
