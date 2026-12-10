//! Quirk toggle flags (WS4 stub). Placeholder: all flags off; the real
//! defaults (shift, load/store increment, vF reset, wrap/clip) are chosen
//! and documented in Phase 4 (D1) with evidence from the games in `roms/`
//! and the Timendus suite. The BNNN jump base was settled earlier, in A2
//! (2026-12-10): V0-based — see `jump_plain`.

/// Configurable CHIP-8 behavior differences; every flag defaults to off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Quirks {
    /// `8XY6`/`8XYE` shift VY into VX (CHIP-8) instead of VX into VF.
    pub shift: bool,
    /// `FX55`/`FX65` leave I unchanged instead of incrementing it.
    pub load_store_inc: bool,
    /// `BNNN` jump base. Default (false) and the project choice, settled in
    /// A2 (2026-12-10): V0-based — PC = V0 + NNN, the original COSMAC VIP
    /// "jump with offset". When true: plain jump to NNN (the CHIP-48 /
    /// SUPER-CHIP reading). Stub: unwired until D1 settles the defaults.
    pub jump_plain: bool,
    /// Logic ops reset VF to 0 instead of leaving it untouched.
    pub vf_reset: bool,
    /// Drawing wraps around the screen instead of clipping at the edges.
    /// Wired in A4b (2026-12-10): the `DXYN` body wraps modulo 64/32; still
    /// off by default (real defaults are D1).
    pub wrap_clip: bool,
}
