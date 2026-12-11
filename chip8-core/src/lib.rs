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
//! the file starts at 0x200; see NOTES.md).
//!
//! Quirks: FX55/FX65 follow the Octo default — I advances by x+1 after the
//! transfer (danm8ku.8o's title_screen steps its 80-byte bitmap with
//! `load v0`; leaving I unchanged drew the title blank, ticket T1) — and
//! vF-order quirks are OFF (reference-verified against the flags/corax+
//! screens). 8XY6/8XYE shift VY into VX — the original CHIP-8 behaviour
//! danm8ku.8o requires (its `8316` must give v3 = v1 >> 1); the shifted-out
//! bit becomes VF, written last.

/// Address where the ROM is loaded (no header — fixtures start with code).
pub const ROM_START: u16 = 0x0200;
/// Address of the 80-byte fontset.
pub const FONT_START: u16 = 0x0050;

/// The standard CHIP-8 fontset: glyphs 0-F, 8x5 pixels.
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
    0xE0, 0x90, 0xE0, 0x90, 0xE0, // D
    0xF0, 0x80, 0xF0, 0x80, 0xF0, // E
    0xF0, 0x80, 0xF0, 0x80, 0x80, // F
];

/// One-line error type; never panics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RomError {
    /// The ROM is empty.
    TooShort,
    /// The ROM is invalid: does not fit memory, or the program hit an
    /// unknown opcode, an empty stack pop, a stack overflow, or ran
    /// outside memory.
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

    /// Execute one instruction. Errors ([`RomError`]) instead of panicking.
    pub fn step(&mut self) -> Result<(), RomError> {
        let at = self.pc as usize;
        if at + 1 >= self.mem.len() {
            return Err(RomError::Invalid);
        }
        let op = u16::from_be_bytes([self.mem[at], self.mem[at + 1]]);
        self.pc = self.pc.wrapping_add(2);
        let x = ((op >> 8) & 0xF) as usize;
        let y = ((op >> 4) & 0xF) as usize;
        let n = (op & 0xF) as usize;
        let nn = (op & 0xFF) as u8;
        let nnn = op & 0x0FFF;

        match op >> 12 {
            0 => match op {
                0x00E0 => self.screen = [[false; 64]; 32],
                0x00EE => {
                    if self.sp == 0 {
                        return Err(RomError::Invalid);
                    }
                    self.sp -= 1;
                    self.pc = self.stack[self.sp as usize];
                }
                _ => return Err(RomError::Invalid), // 0NNN machine code: not plain CHIP-8
            },
            1 => self.pc = nnn,
            2 => {
                if self.sp >= self.stack.len() as u16 {
                    return Err(RomError::Invalid); // stack overflow
                }
                self.stack[self.sp as usize] = self.pc;
                self.sp += 1;
                self.pc = nnn;
            }
            3 => {
                if self.v[x] == nn {
                    self.skip();
                }
            }
            4 => {
                if self.v[x] != nn {
                    self.skip();
                }
            }
            5 if n == 0 => {
                if self.v[x] == self.v[y] {
                    self.skip();
                }
            }
            9 if n == 0 => {
                if self.v[x] != self.v[y] {
                    self.skip();
                }
            }
            5 | 9 => return Err(RomError::Invalid), // 5XY1..3 / 9XY1..3: SCHIP/CHIP-8E
            6 => self.v[x] = nn,
            7 => self.v[x] = self.v[x].wrapping_add(nn),
            8 => self.op_8xy(op, x, y)?,
            0xA => self.i = nnn,
            0xB => self.pc = (nnn + self.v[0] as u16) & 0x0FFF,
            0xC => {
                let r = self.rng_next();
                self.v[x] = r & nn;
            }
            0xD => self.draw(x, y, n),
            0xE => match nn {
                0x9E => {
                    if self.key_pressed(self.v[x]) {
                        self.skip();
                    }
                }
                0xA1 => {
                    if !self.key_pressed(self.v[x]) {
                        self.skip();
                    }
                }
                _ => return Err(RomError::Invalid),
            },
            0xF => self.op_fx(x, nn)?,
            _ => unreachable!("op >> 12 covers 0..=15"),
        }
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

    /// One 60 Hz frame tick: decrement the delay and sound timers
    /// (saturating at 0). The frontend calls this once per frame.
    pub fn tick(&mut self) {
        self.delay = self.delay.saturating_sub(1);
        self.sound = self.sound.saturating_sub(1);
    }

    // -- internals ---------------------------------------------------------

    fn skip(&mut self) {
        self.pc = self.pc.wrapping_add(2);
    }

    fn key_pressed(&self, key: u8) -> bool {
        key < 16 && self.keys[key as usize]
    }

    fn pressed_key(&self) -> Option<u8> {
        self.keys.iter().position(|&k| k).map(|k| k as u8)
    }

    /// Deterministic xorshift32; seeded fixed so runs are reproducible.
    fn rng_next(&mut self) -> u8 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x & 0xFF) as u8
    }

    fn op_8xy(&mut self, op: u16, x: usize, y: usize) -> Result<(), RomError> {
        match op & 0xF {
            0x0 => self.v[x] = self.v[y],
            0x1 => self.v[x] |= self.v[y],
            0x2 => self.v[x] &= self.v[y],
            0x3 => self.v[x] ^= self.v[y],
            0x4 => {
                let sum = self.v[x] as u16 + self.v[y] as u16;
                self.v[x] = sum as u8;
                self.v[15] = u8::from(sum > 0xFF);
            }
            0x5 => {
                let (diff, borrow) = self.v[x].overflowing_sub(self.v[y]);
                self.v[x] = diff;
                self.v[15] = u8::from(!borrow);
            }
            // Quirks: Octo defaults as the fixture games need them. 8XY6/8XYE
            // shift VY into VX — the original CHIP-8 behaviour danm8ku.8o
            // relies on (`v3 >>= v1` compiles to 8316 and must give v3 =
            // v1 >> 1; tests/shift_vy.rs). The bit shifted out of VY becomes
            // VF, written AFTER VX so an aliased VF write lands last — what
            // the flags test's own checks require (tests/shift_alias.rs,
            // .git/openloop-ref/flags.png; X == Y there, so both readings
            // agree on the reference screens).
            0x6 => {
                let lsb = self.v[y] & 1;
                self.v[x] = self.v[y] >> 1;
                self.v[15] = lsb;
            }
            0x7 => {
                let (diff, borrow) = self.v[y].overflowing_sub(self.v[x]);
                self.v[x] = diff;
                self.v[15] = u8::from(!borrow);
            }
            0xE => {
                let msb = self.v[y] >> 7;
                self.v[x] = self.v[y] << 1;
                self.v[15] = msb;
            }
            _ => return Err(RomError::Invalid),
        }
        Ok(())
    }

    fn draw(&mut self, x: usize, y: usize, n: usize) {
        let sx = self.v[x] as u16;
        let sy = self.v[y] as u16;
        let mut collision = false;
        for row in 0..n {
            let byte = self.mem[(self.i as usize + row) & 0xFFF];
            for bit in 0..8 {
                if byte & (0x80 >> bit) != 0 {
                    let px = ((sx + bit as u16) & 63) as usize;
                    let py = ((sy + row as u16) & 31) as usize;
                    if self.screen[py][px] {
                        collision = true;
                    }
                    self.screen[py][px] ^= true;
                }
            }
        }
        self.v[15] = u8::from(collision);
    }

    fn op_fx(&mut self, x: usize, nn: u8) -> Result<(), RomError> {
        match nn {
            0x07 => self.v[x] = self.delay,
            0x0A => match self.pressed_key() {
                Some(k) => self.v[x] = k,
                // No key yet: rewind so the next step retries this instruction.
                None => self.pc = self.pc.wrapping_sub(2),
            },
            0x15 => self.delay = self.v[x],
            0x18 => self.sound = self.v[x],
            0x1E => {
                let (sum, overflow) = self.i.overflowing_add(self.v[x] as u16);
                self.i = sum;
                self.v[15] = u8::from(sum > 0xFFF || overflow);
            }
            0x29 => self.i = FONT_START + 5 * self.v[x] as u16,
            0x33 => {
                let val = self.v[x] as u32;
                let digits = [val / 100, (val / 10) % 10, val % 10];
                for (k, d) in digits.iter().enumerate() {
                    self.mem[(self.i as usize + k) & 0xFFF] = *d as u8;
                }
            }
            // Octo default (quirks off): I advances by x+1 after the transfer.
            0x55 => {
                for k in 0..=x {
                    self.mem[(self.i as usize + k) & 0xFFF] = self.v[k];
                }
                self.i = (self.i + x as u16 + 1) & 0xFFF;
            }
            0x65 => {
                for k in 0..=x {
                    self.v[k] = self.mem[(self.i as usize + k) & 0xFFF];
                }
                self.i = (self.i + x as u16 + 1) & 0xFFF;
            }
            _ => return Err(RomError::Invalid),
        }
        Ok(())
    }
}
