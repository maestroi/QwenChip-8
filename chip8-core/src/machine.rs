//! Machine state: memory, 64x32 screen, PC, tick/frame counters, quirks.
//!
//! WS2: `Machine::new` loads the ROM at the documented base 0x200 (CHIP-8
//! convention: 0x000-0x1FF is reserved), the screen starts blank, counters
//! start at zero. Timers/keypad/beep land with the increments that need them
//! (A7/A8). WS-WIRE2: `frame()` now runs `cpu::run_cycles` with the provisional
//! `CYCLES_PER_FRAME` budget (placeholder until B2/D6 tune it).

use crate::quirks::Quirks;

/// Screen width in pixels (CHIP-8: 64).
pub const SCREEN_WIDTH: usize = 64;
/// Screen height in pixels (CHIP-8: 32).
pub const SCREEN_HEIGHT: usize = 32;
/// Documented ROM base address; memory below it stays reserved/blank.
pub const ROM_BASE: u16 = 0x200;
/// CHIP-8 address space is 4 KiB.
pub const MEMORY_SIZE: usize = 4096;
/// Provisional instructions executed per `frame()`: 10 at ~60 Hz ≈ 600 IPS,
/// inside GOAL's ~500-700 IPS target. PLACEHOLDER until B2/D6 tune it.
pub const CYCLES_PER_FRAME: u32 = 10;

/// The whole emulator state. `cpu.rs` executes opcodes against these fields;
/// the cli only reads `screen()` / drives `frame()` and `set_key()`.
pub struct Machine {
    pub(crate) memory: [u8; MEMORY_SIZE],
    pub(crate) screen: [[bool; SCREEN_WIDTH]; SCREEN_HEIGHT],
    pub(crate) pc: u16,
    ticks: u64,
    frames: u64,
    quirks: Quirks,
}

impl Machine {
    /// Load `rom` at `ROM_BASE` with a blank 64x32 screen and zero counters.
    /// A ROM longer than the space above the base is truncated (documented).
    pub fn new(rom: &[u8], quirks: Quirks) -> Self {
        let mut memory = [0u8; MEMORY_SIZE];
        let end = ROM_BASE as usize + rom.len();
        if end <= MEMORY_SIZE {
            memory[ROM_BASE as usize..end].copy_from_slice(rom);
        }
        Machine {
            memory,
            screen: [[false; SCREEN_WIDTH]; SCREEN_HEIGHT],
            pc: ROM_BASE,
            ticks: 0,
            frames: 0,
            quirks,
        }
    }

    /// Full address space (tests + later FX55/FX65).
    pub fn memory(&self) -> &[u8] {
        &self.memory
    }

    /// The 64x32 framebuffer, `screen[y][x]`.
    pub fn screen(&self) -> &[[bool; SCREEN_WIDTH]; SCREEN_HEIGHT] {
        &self.screen
    }

    /// Current program counter (tests/diagnostics; the CPU owns it).
    pub fn pc(&self) -> u16 {
        self.pc
    }

    /// Number of `tick()` calls (timer clock, ~60 Hz once A7b lands).
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// Number of `frame()` calls.
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// The quirks configuration this machine runs with.
    pub fn quirks(&self) -> Quirks {
        self.quirks
    }

    /// Set one pixel directly. Test/diagnostic helper until the DXYN draw
    /// opcode (A4) owns pixel changes; bounds-checked, ignores out-of-range.
    pub fn set_pixel(&mut self, x: usize, y: usize, on: bool) {
        if x < SCREEN_WIDTH && y < SCREEN_HEIGHT {
            self.screen[y][x] = on;
        }
    }

    /// Advance the timer clock by one (~60 Hz once A7b adds decay).
    pub fn tick(&mut self) {
        self.ticks += 1;
    }

    /// One frame: tick (~60 Hz clock) plus the provisional cycles-per-frame
    /// budget of opcodes (WS-WIRE2). The budget is a placeholder until B2/D6
    /// tune it; `run_cycles` lives in `cpu.rs` and executes the opcodes that
    /// have landed so far (00E0/0000; Group A adds the rest).
    pub fn frame(&mut self) {
        self.tick();
        self.run_cycles(CYCLES_PER_FRAME);
        self.frames += 1;
    }
}
