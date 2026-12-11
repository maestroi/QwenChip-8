//! chip8-core — the CHIP-8 emulator core.
//!
//! Zero I/O, zero dependencies: ROM bytes come in as `&[u8]`, the framebuffer
//! goes out as `&[[bool; 64]; 32]`. The frontend (chip8-cli) drives timers and
//! keys; this crate never touches a clock, a file or a terminal.
//!
//! Memory layout: the standard CHIP-8 fontset (16 glyphs of 8x5) lives at
//! `0x050..0x09F`; the ROM is loaded at `0x200` (the classic interpreter
//! layout — every fixture in `roms/` is written for it: br8kout's first
//! instruction is `JP 0x29F`, which only lands inside a 199-byte file when
//! the file starts at 0x200).

/// Address where the ROM is loaded (no header — fixtures start with code).
pub const ROM_START: u16 = 0x0200;
/// Address of the 80-byte fontset.
pub const FONT_START: u16 = 0x0050;

/// The standard CHIP-8 fontset: glyphs 0-F, 8x5 pixels, `0xF0,0x90,...` style.
pub const FONTSET: [u8; 80] = [
    0xF0, 0x90, 0x90, 0x90, 0xF0, // 0
    0x20, 0x60, 0x20, 0x20, 0x70, // 1
    0xF0, 0x10, 0xF0, 0x80, 0xF0, // 2
    0xF0, 0x10, 0xF0, 0x10, 0xF0, // 3
    0x90, 0x90, 0xF0, 0x10, 0x10, // 4
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // 5
    0xF0, 0x80, 0xF0, 0x90, 0xF0, // 6
    0xF0, 0x10, 0x20, 0x40, 0x40, // 7
    0xF0, 0x90, 0xF0, 0x90, 0xF0, // 8
    0xF0, 0x90, 0xF0, 0x10, 0xF0, // 9
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // A
    0xE0, 0x90, 0xE0, 0x90, 0x90, // B
    0xF0, 0x80, 0x80, 0x80, 0xF0, // C
    0xE0, 0x90, 0x90, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

/// One-line error type; never panics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RomError {
    /// The ROM is empty.
    TooShort,
    /// The ROM is invalid: does not fit memory, or the program hit an
    /// unknown opcode / ran outside memory.
    Invalid,
}

impl std::fmt::Display for RomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            RomError::TooShort => "ROM is too short (empty)",
            RomError::Invalid => "invalid ROM: unknown opcode or program counter out of range",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for RomError {}

/// The emulator state: CPU, memory, display, timers, keypad.
// Skeleton stub: `step` is not implemented yet, so most fields are unread.
// This allow is removed once `step` lands (TDD: tests come first).
#[allow(dead_code)]
pub struct Chip8 {
    mem: [u8; 4096],
    v: [u8; 16],
    stack: [u16; 16],
    sp: u16,
    i: u16,
    pc: u16,
    delay: u8,
    sound: u8,
    keys: [bool; 16],
    screen: [[bool; 64]; 32],
    rng: u32,
}

impl Default for Chip8 {
    fn default() -> Self {
        Chip8::new(&[0x00, 0x00]).unwrap_or(Chip8 {
            mem: [0; 4096],
            v: [0; 16],
            stack: [0; 16],
            sp: 0,
            i: 0,
            pc: ROM_START,
            delay: 0,
            sound: 0,
            keys: [false; 16],
            screen: [[false; 64]; 32],
            rng: 0x2545_F491,
        })
    }
}

impl Chip8 {
    /// Load `rom` at [`ROM_START`]; the fontset is written to `FONT_START`.
    pub fn new(rom: &[u8]) -> Result<Chip8, RomError> {
        if rom.is_empty() {
            return Err(RomError::TooShort);
        }
        if rom.len() > 0x1000 - ROM_START as usize {
            return Err(RomError::Invalid);
        }
        let mut chip = Chip8 {
            mem: [0; 4096],
            v: [0; 16],
            stack: [0; 16],
            sp: 0,
            i: 0,
            pc: ROM_START,
            delay: 0,
            sound: 0,
            keys: [false; 16],
            screen: [[false; 64]; 32],
            rng: 0x2545_F491,
        };
        chip.mem[FONT_START as usize..FONT_START as usize + 80].copy_from_slice(&FONTSET);
        chip.mem[ROM_START as usize..ROM_START as usize + rom.len()].copy_from_slice(rom);
        Ok(chip)
    }

    /// Execute one instruction. Stub: not implemented yet.
    pub fn step(&mut self) -> Result<(), RomError> {
        Ok(())
    }

    /// The 64x32 framebuffer.
    pub fn screen(&self) -> &[[bool; 64]; 32] {
        &self.screen
    }

    /// Press or release a hex keypad key (0..=0xF).
    pub fn set_key(&mut self, key: u8, pressed: bool) {
        if key < 16 {
            self.keys[key as usize] = pressed;
        }
    }

    /// Delay timer value (ticked by the frontend at 60 Hz).
    pub fn delay_timer(&self) -> u8 {
        self.delay
    }

    /// Sound timer value (ticked by the frontend at 60 Hz).
    pub fn sound_timer(&self) -> u8 {
        self.sound
    }

    /// The 16 value registers (read-only view for tests and frontends).
    pub fn regs(&self) -> &[u8; 16] {
        &self.v
    }

    /// The program counter.
    pub fn pc(&self) -> u16 {
        self.pc
    }
}
