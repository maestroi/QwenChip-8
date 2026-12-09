// chip8-core: CHIP-8 emulation logic (std-only, no unsafe).

/// Configurable quirk flags; defaults = original COSMAC VIP behaviour.
/// Increment 2.12b (roms/5-quirks.ch8) decides the final configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quirks {
    /// Draw wraps around screen edges instead of clipping.
    pub wrap: bool,
    /// Shift instructions reset VF (LSB behaviour) instead of leaving it untouched.
    pub shift_vf_reset: bool,
    /// Load/store (FX55/FX65) advances I by x+1 instead of leaving it unchanged.
    pub load_store_inc_i: bool,
    /// Bnnn jumps to PC+V0 instead of PC+kk.
    pub jump_offset: bool,
}

impl Default for Quirks {
    fn default() -> Self {
        Self {
            wrap: true,
            shift_vf_reset: false,
            load_store_inc_i: false,
            jump_offset: false,
        }
    }
}

/// Full CHIP-8 state: 4K memory, 64x32 display, 16 registers, stack, timers.
pub struct Emulator {
    pub memory: [u8; 4096],
    pub display: [bool; 64 * 32],
    pub v: [u8; 16],
    pub i: u16,
    pub pc: u16,
    pub stack: [u16; 16],
    pub sp: usize,
    pub dt: u8,
    pub st: u8,
    pub keys: [bool; 16],
    pub sound: bool,
    pub quirks: Quirks,
}

impl Default for Emulator {
    fn default() -> Self {
        Self::new()
    }
}

impl Emulator {
    /// Fresh emulator in the documented initial state: pc = 0x200, everything
    /// else zeroed. The fontset is written here in increment 1.5.
    pub fn new() -> Self {
        Self {
            memory: [0; 4096],
            display: [false; 64 * 32],
            v: [0; 16],
            i: 0,
            pc: 0x200,
            stack: [0; 16],
            sp: 0,
            dt: 0,
            st: 0,
            keys: [false; 16],
            sound: false,
            quirks: Quirks::default(),
        }
    }

    /// Load a ROM (headerless, per CHIP-8 convention) at 0x200 and start it
    /// there. Max size is the documented 3.5K (4096 - 512); a rejected ROM
    /// leaves the emulator untouched.
    pub fn load_rom(&mut self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() > 4096 - 0x200 {
            return Err(format!("ROM too large: {} bytes (max 3584)", bytes.len()));
        }
        self.memory[0x200..0x200 + bytes.len()].copy_from_slice(bytes);
        self.pc = 0x200;
        Ok(())
    }
}
