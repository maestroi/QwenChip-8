//! Machine state: memory, 64x32 screen, PC, call stack (A2: 16-level ring
//! for `2NNN`/`00EE`), tick/frame counters, quirks.
//!
//! WS2: `Machine::new` loads the ROM at the documented base 0x200 (CHIP-8
//! convention: 0x000-0x1FF is reserved), the screen starts blank, counters
//! start at zero. Timer state landed with A7a (delay/sound timers + `beep()`),
//! decay with A7b (`tick()` counts both down at ~60 Hz), keypad state with A8a
//! (`keypad` + `set_key`, polled by `EX9E`/`EXA1` in `cpu.rs`). WS-WIRE2: `frame()` now runs `cpu::run_cycles` with the provisional
//! `CYCLES_PER_FRAME` budget (placeholder until B2/D6 tune it).

use crate::quirks::Quirks;

/// Screen width in pixels (CHIP-8: 64).
pub const SCREEN_WIDTH: usize = 64;
/// Screen height in pixels (CHIP-8: 32).
pub const SCREEN_HEIGHT: usize = 32;
/// Documented ROM base address; memory below it stays reserved/blank.
pub const ROM_BASE: u16 = 0x200;
/// Base of the 0–F font (5 bytes/glyph, 80 bytes total, 0x050–0x09F);
/// `FX29` (A9a) points I at `FONT_BASE + (VX & 0x0F) * 5`.
pub const FONT_BASE: u16 = 0x050;
/// CHIP-8 address space is 4 KiB.
pub const MEMORY_SIZE: usize = 4096;
/// Instructions executed per `frame()` (B2, chosen value): 10 at the ~60 Hz
/// frame rate = 600 IPS, inside GOAL's ~500-700 IPS window (GOAL.md line 15).
/// The frame loop is deterministic: one frame = one `tick()` + exactly this
/// many `run_cycles` (fewer only while an FX0A blocks).
pub const CYCLES_PER_FRAME: u32 = 10;
/// Call-stack depth (A2): 16 levels, used as a ring; overflow wraps
/// (documented placeholder — no games in `roms/` nest that deep).
pub const STACK_SIZE: usize = 16;

/// The whole emulator state. `cpu.rs` executes opcodes against these fields;
/// the cli only reads `screen()` / drives `frame()` and `set_key()`.
pub struct Machine {
    pub(crate) memory: [u8; MEMORY_SIZE],
    pub(crate) screen: [[bool; SCREEN_WIDTH]; SCREEN_HEIGHT],
    pub(crate) pc: u16,
    /// The 16 data registers V0–VF (A1: written by 6XNN/7XNN/8XY0).
    pub(crate) v: [u8; 16],
    /// The address register I (A1: written by ANNN).
    pub(crate) i: u16,
    /// Call stack (A2: 2NNN pushes, 00EE pops), ring of `STACK_SIZE`.
    pub(crate) stack: [u16; STACK_SIZE],
    /// Ring index: next push slot / one past the last pop.
    pub(crate) sp: usize,
    ticks: u64,
    frames: u64,
    /// Instructions actually executed (B2): observable so tests can assert
    /// that N unblocked frames execute exactly N * `CYCLES_PER_FRAME`.
    pub(crate) cycles: u64,
    quirks: Quirks,
    /// xorshift32 state for `CXNN` (A6d). Fixed non-zero seed: the stream
    /// is deterministic per process so headless runs/tests are
    /// reproducible; games only need variety, not entropy.
    rand_state: u32,
    /// Delay timer (A7a): written by `FX15`, read by `FX07`, decays in
    /// `tick()` (A7b).
    pub(crate) delay_timer: u8,
    /// Sound timer (A7a): written by `FX18`; `beep()` reports "above 0"
    /// (flag only, no sound — GOAL non-goal); decays in `tick()` (A7b).
    pub(crate) sound_timer: u8,
    /// Keypad state (A8a): the 16 hex keys 0–F, all released at start;
    /// written by `set_key`, read by `EX9E`/`EXA1` in `cpu.rs`.
    pub(crate) keypad: [bool; 16],
    /// A8b wait-for-key: true while an `FX0A` is blocked on a key
    /// press; `run_cycles` resumes it as soon as any key is held.
    pub(crate) waiting_key: bool,
}

impl Machine {
    /// Load `rom` at `ROM_BASE` with a blank 64x32 screen and zero counters;
    /// the 0–F font (A5a) is written at 0x050 first.
    /// A ROM longer than the space above the base is truncated (documented).
    pub fn new(rom: &[u8], quirks: Quirks) -> Self {
        let mut memory = [0u8; MEMORY_SIZE];
        // A5a: the 16-char 0–F font (5 bytes each, 80 bytes) at the
        // documented base 0x050, range 0x050–0x09F, below the ROM base.
        // Glyph bytes per the Timendus "Write a Chip-8 emulator" guide.
        const FONT: [[u8; 5]; 16] = [
            [0xF0, 0x90, 0x90, 0x90, 0xF0], // 0
            [0x20, 0x60, 0x20, 0x20, 0x70], // 1
            [0xF0, 0x10, 0xF0, 0x80, 0xF0], // 2
            [0xF0, 0x10, 0xF0, 0x10, 0xF0], // 3
            [0x90, 0x90, 0xF0, 0x10, 0x10], // 4
            [0xF0, 0x80, 0xF0, 0x10, 0xF0], // 5
            [0xF0, 0x80, 0xF0, 0x90, 0xF0], // 6
            [0xF0, 0x10, 0x20, 0x40, 0x40], // 7
            [0xF0, 0x90, 0xF0, 0x90, 0xF0], // 8
            [0xF0, 0x90, 0xF0, 0x10, 0xF0], // 9
            [0xF0, 0x90, 0xF0, 0x90, 0x90], // A
            [0xE0, 0x90, 0xE0, 0x90, 0xE0], // B
            [0xF0, 0x80, 0x80, 0x80, 0xF0], // C
            [0xE0, 0x90, 0x90, 0x90, 0xE0], // D
            [0xF0, 0x80, 0xF0, 0x80, 0xF0], // E
            [0xF0, 0x80, 0xF0, 0x80, 0x80], // F
        ];
        for (idx, glyph) in FONT.iter().enumerate() {
            let base = (FONT_BASE + idx as u16 * 5) as usize;
            memory[base..base + 5].copy_from_slice(glyph);
        }
        let end = ROM_BASE as usize + rom.len();
        if end <= MEMORY_SIZE {
            memory[ROM_BASE as usize..end].copy_from_slice(rom);
        }
        Machine {
            memory,
            screen: [[false; SCREEN_WIDTH]; SCREEN_HEIGHT],
            pc: ROM_BASE,
            v: [0u8; 16],
            i: 0,
            stack: [0u16; STACK_SIZE],
            sp: 0,
            ticks: 0,
            frames: 0,
            cycles: 0,
            quirks,
            rand_state: 0x2545_F491, // classic non-zero xorshift32 seed
            delay_timer: 0,
            sound_timer: 0,
            keypad: [false; 16],
            waiting_key: false,
        }
    }

    /// Next pseudo-random byte (A6d `CXNN`): xorshift32 step, low byte.
    pub(crate) fn next_rand(&mut self) -> u8 {
        let mut x = self.rand_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rand_state = x;
        (x & 0xFF) as u8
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

    /// One of the 16 data registers V0–VF (tests/diagnostics; the CPU
    /// writes them via 6XNN/7XNN/8XY0, A1). Out-of-range indices read 0.
    pub fn v(&self, x: u8) -> u8 {
        if x < 16 {
            self.v[x as usize]
        } else {
            0
        }
    }

    /// The address register I (tests/diagnostics; written by ANNN, A1).
    pub fn i(&self) -> u16 {
        self.i
    }

    /// Number of `tick()` calls (timer clock, ~60 Hz — one per frame).
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// Number of `frame()` calls.
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// Instructions actually executed (B2): counts every opcode `execute`
    /// ran, so a blocked FX0A freezes it while `tick()` keeps advancing.
    pub fn cycles(&self) -> u64 {
        self.cycles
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

    /// Beep flag (A7a): true while the sound timer set by `FX18` is
    /// above 0 (Timendus guide: the sound timer "makes a beeping sound
    /// as long as it's above 0"). Flag only — no sound output.
    pub fn beep(&self) -> bool {
        self.sound_timer > 0
    }

    /// Press or release one of the 16 hex keypad keys (A8a); the cli
    /// drives this (ARCHITECTURE interface). Out-of-range keys are
    /// ignored (documented: the keypad is hexadecimal, 0–F only).
    pub fn set_key(&mut self, key: u8, pressed: bool) {
        if key < 16 {
            self.keypad[key as usize] = pressed;
        }
    }

    /// Advance the timer clock by one (~60 Hz: the CLI drives one frame per
    /// 1/60 s and `frame()` calls `tick()` once). A7b decay: both timers
    /// count down by 1 per tick and clamp at 0 (Timendus guide: they run at
    /// 60 Hz and never wrap).
    pub fn tick(&mut self) {
        self.ticks += 1;
        self.delay_timer = self.delay_timer.saturating_sub(1);
        self.sound_timer = self.sound_timer.saturating_sub(1);
    }

    /// One frame (B2 deterministic loop): one `tick()` on the ~60 Hz timer
    /// clock plus a fixed budget of `CYCLES_PER_FRAME` opcodes via
    /// `cpu::run_cycles` — 600 IPS total, inside GOAL's ~500-700 window.
    /// The budget executes in full unless an FX0A wait blocks execution
    /// (timers still tick while blocked; see `chip8-core/tests/b2.rs`).
    pub fn frame(&mut self) {
        self.tick();
        self.run_cycles(CYCLES_PER_FRAME);
        self.frames += 1;
    }
}
