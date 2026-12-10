//! 4 KiB RAM: the CHIP-8 address space. The fontset lives at 0x050 and ROMs
//! are loaded at 0x200 (documented layout: Wikipedia "CHIP-8" Memory section,
//! Cowgod's Chip-8 Technical Reference).
//!
//! Thin slice per PLAN.md Phase 0a: `read`/`write`/`load_rom` plus the
//! fontset. The rest of the memory API arrives with the Phase 1 increments.

/// Total CHIP-8 address space: 4 KiB.
pub const RAM_SIZE: usize = 4096;

/// Address of the built-in fontset (16 glyphs of 5 bytes = 80 bytes).
pub const FONTSET_ADDRESS: u16 = 0x050;

/// Address where ROM programs are loaded (the interpreter's space below is
/// unused on modern hosts, but programs must not rely on it).
pub const ROM_ADDRESS: u16 = 0x200;

/// The standard CHIP-8 fontset: glyphs '0'..'F', 5 bytes each, MSB = the
/// leftmost pixel of the row. Documented value (Cowgod's Chip-8 Technical
/// Reference; the 4x5 font referenced by the Timendus suite's FX29 test).
const FONTSET: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x10, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xF0, 0x90, 0xF0, 0x90, 0x90, // A
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

/// Failure of [`Memory::load_rom`]: the ROM does not fit below 0x1000.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    /// ROM length in bytes; only `RAM_SIZE - ROM_ADDRESS` bytes fit.
    RomTooLarge(usize),
}

/// The 4 KiB CHIP-8 address space with the fontset preloaded at 0x050.
#[derive(Debug, Clone)]
pub struct Memory {
    data: [u8; RAM_SIZE],
}

impl Memory {
    /// Fresh RAM: all zero, fontset copied to [`FONTSET_ADDRESS`].
    #[must_use]
    pub fn new() -> Self {
        let mut data = [0_u8; RAM_SIZE];
        data[FONTSET_ADDRESS as usize..FONTSET_ADDRESS as usize + FONTSET.len()]
            .copy_from_slice(&FONTSET);
        Self { data }
    }

    /// Read one byte. Panics if `address` is outside the 4 KiB space
    /// (a programming error, never reachable from valid opcodes).
    #[must_use]
    pub fn read(&self, address: u16) -> u8 {
        self.data[address as usize]
    }

    /// Write one byte. Panics if `address` is outside the 4 KiB space.
    pub fn write(&mut self, address: u16, value: u8) {
        self.data[address as usize] = value;
    }

    /// Load a ROM at [`ROM_ADDRESS`]. Returns [`MemoryError::RomTooLarge`]
    /// without touching RAM if the ROM does not fit in 0x200..=0xFFF.
    pub fn load_rom(&mut self, rom: &[u8]) -> Result<(), MemoryError> {
        let max = RAM_SIZE - ROM_ADDRESS as usize;
        if rom.len() > max {
            return Err(MemoryError::RomTooLarge(rom.len()));
        }
        self.data[ROM_ADDRESS as usize..ROM_ADDRESS as usize + rom.len()].copy_from_slice(rom);
        Ok(())
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}
