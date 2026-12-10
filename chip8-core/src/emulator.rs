//! The emulator: owns memory, screen, quirks and the program counter, and
//! executes one instruction per [`Emulator::step`].
//!
//! Thin slice per PLAN.md Phase 0a: [`Emulator::new`] wires [`Memory`]
//! (fontset + ROM at 0x200) with a blank [`Screen`], and `step()` decodes
//! only `00E0` (CLS) and `0000` (nop) — documented semantics per the
//! Wikipedia "CHIP-8" instruction set and Cowgod's reference. The remaining
//! opcode families, VM registers, keypad and timers land with the Phase 1/2
//! increments (ARCHITECTURE.md).

use crate::memory::{Memory, MemoryError, RAM_SIZE, ROM_ADDRESS};
use crate::quirks::Quirks;
use crate::screen::Screen;

/// Cycles consumed per executed instruction. The delay/sound timers run at
/// 60 Hz off these cycles (Phase 2), so each instruction costs 1 cycle.
pub const CYCLES_PER_INSTRUCTION: u32 = 1;

/// The CHIP-8 machine state and its step loop.
pub struct Emulator {
    /// 64x32 framebuffer (public per ARCHITECTURE.md; the CLI reads it).
    pub screen: Screen,
    /// Set when the sound timer hits 0 (Phase 2); always `false` here.
    pub beep_flag: bool,
    /// The quirk configuration this instance executes with.
    pub quirks: Quirks,
    memory: Memory,
    pc: u16,
}

impl Emulator {
    /// Fresh machine: blank screen, ROM loaded at [`ROM_ADDRESS`].
    /// Returns [`MemoryError::RomTooLarge`] if the ROM does not fit below
    /// 0x1000 (RAM is untouched in that case).
    pub fn new(rom: &[u8], quirks: Quirks) -> Result<Self, MemoryError> {
        let mut memory = Memory::new();
        memory.load_rom(rom)?;
        Ok(Self {
            screen: Screen::new(),
            beep_flag: false,
            quirks,
            memory,
            pc: ROM_ADDRESS,
        })
    }

    /// Execute the instruction at PC and advance PC by 2 (big-endian fetch,
    /// the documented CHIP-8 encoding). Returns the cycles consumed.
    ///
    /// Undecoded opcodes are skipped without effect until the Phase 2
    /// increments land; `00E0` clears the screen, `0000` is a nop.
    pub fn step(&mut self) -> u32 {
        let opcode = self.fetch();
        match opcode {
            0x00E0 => self.screen.clear(),
            0x0000 => {} // nop
            _ => {}      // decoded by the Phase 2 opcode increments
        }
        CYCLES_PER_INSTRUCTION
    }

    /// Read pixel (x, y) from the framebuffer.
    #[must_use]
    pub fn pixel(&self, x: u8, y: u8) -> bool {
        self.screen.pixel(x, y)
    }

    /// Fetch the big-endian 16-bit instruction at PC and advance PC by 2.
    /// PC is 12-bit: addresses wrap at the end of RAM (0x1000), the
    /// documented CHIP-8 addressing (Cowgod reference), so a ROM that runs
    /// off its end keeps stepping instead of reading outside the 4 KB space.
    fn fetch(&mut self) -> u16 {
        let wrap = |address: u16| address & (RAM_SIZE as u16 - 1);
        let hi = self.memory.read(wrap(self.pc));
        let lo = self.memory.read(wrap(self.pc.wrapping_add(1)));
        self.pc = wrap(self.pc.wrapping_add(2));
        u16::from_be_bytes([hi, lo])
    }
}
