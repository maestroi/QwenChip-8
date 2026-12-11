//! Configurable hardware quirks (GOAL.md: "shift, load/store increment,
//! jump-with-offset, vF reset, wrap/clip").
//!
//! Semantics per the Timendus suite README and the write-a-chip-8-emulator
//! guide (mirrored read-only under .git/openloop-ref/):
//! - `shift` off = VIP: 8XY6/8XYE put VY into VX, then shift VX; VF = bit
//!   shifted out. On = CHIP-48/SUPER-CHIP: shift VX in place, ignore VY.
//! - `load_store_inc` on = VIP: Fx55/Fx65 increment I as they store/load
//!   (I ends at I+X+1). Off = modern: I unchanged. Default ON (VIP):
//!   danm8ku's startup grid loop (0x02CA) relies on the increment to walk
//!   its sprite data and draw the "DANM8KU" title — verified pixel-exact
//!   against the chip8Archive title.gif reference (see
//!   chip8-core/tests/danm8ku_title.rs). Every other ROM in roms/ renders
//!   byte-identical frames either way, so the default is safe for them.
//! - `jump_offset` on = CHIP-48/SUPER-CHIP: BNNN jumps to NNN + V<X> where X
//!   is the high nibble of NNN. Off = VIP: BNNN uses V0.
//! - `vf_reset` on = VIP: 8XY1/8XY2/8XY3 (AND/OR/XOR) reset VF to 0.
//! - `clip`/`wrap` are mutually exclusive: clip = sprite pixels beyond the
//!   bottom edge are dropped; wrap = they reappear at the top. Start
//!   coordinates wrap (x % 64, y % 32) either way. Default: clip.
//!
//! `5-quirks.ch8` is an explicit non-goal (GOAL.md); these defaults are
//! chosen so the games in roms/ play. M3 validates them against corax+ and
//! flags.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quirks {
    pub shift: bool,
    pub load_store_inc: bool,
    pub jump_offset: bool,
    pub vf_reset: bool,
    pub wrap: bool,
    pub clip: bool,
}

impl Quirks {
    pub fn game_defaults() -> Quirks {
        Quirks {
            shift: false,
            load_store_inc: true,
            jump_offset: false,
            vf_reset: true,
            wrap: false,
            clip: true,
        }
    }
}

impl Default for Quirks {
    fn default() -> Quirks {
        Quirks::game_defaults()
    }
}
