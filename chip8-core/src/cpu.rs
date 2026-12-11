//! The CHIP-8 CPU: pure emulation, std-only, no I/O, no unsafe.
//!
//! Opcode semantics follow the documented references in REFERENCES.md
//! (write-a-chip-8-emulator guide + Timendus suite README, mirrored
//! read-only under .git/openloop-ref/): flag rules, 8XY5/7 borrow, DXYN
//! clip-not-wrap with coordinate wrap, fontset at 0x050-0x09F, ROM at 0x200.

use crate::quirks::Quirks;

const WIDTH: usize = 64;
const HEIGHT: usize = 32;
const ROM_BASE: u16 = 0x0200;
const FONT_BASE: usize = 0x0050;
const TIMER_PERIOD_MS: u32 = 16; // ~60 Hz timers (GOAL.md)
const INSTRUCTIONS_PER_SECOND: u32 = 600; // GOAL.md: ~500-700 ips

/// Standard 4x5 font glyphs for 0-F, at 0x050..0x09F (documented CHIP-8
/// fontset; the write-a-chip-8-emulator guide lists the same bytes).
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

pub struct Cpu {
    mem: [u8; 4096],
    v: [u8; 16],
    fb: [[bool; WIDTH]; HEIGHT],
    stack: [u16; 16],
    sp: usize,
    i: u16,
    pc: u16,
    delay: u8,
    sound: u8,
    keys: [bool; 16],
    quirks: Quirks,
    timer_ms: u32,
    rng: u32,
}

impl Cpu {
    /// Load the fontset and the ROM at 0x200; PC starts at the ROM.
    pub fn new(rom: &[u8], quirks: Quirks) -> Cpu {
        let mut mem = [0u8; 4096];
        mem[FONT_BASE..FONT_BASE + FONTSET.len()].copy_from_slice(&FONTSET);
        let len = rom.len().min(mem.len() - ROM_BASE as usize);
        mem[ROM_BASE as usize..ROM_BASE as usize + len].copy_from_slice(&rom[..len]);
        Cpu {
            mem,
            v: [0; 16],
            fb: [[false; WIDTH]; HEIGHT],
            stack: [0; 16],
            sp: 0,
            i: 0,
            pc: ROM_BASE,
            delay: 0,
            sound: 0,
            keys: [false; 16],
            quirks,
            timer_ms: 0,
            rng: 0x1A2C_3E4D, // deterministic seed; CXNN masks, never 0..NN
        }
    }

    /// Execute one instruction. Unknown opcodes are ignored (total: never
    /// panics, PC always wraps at 0x1000).
    pub fn step(&mut self) {
        let at = self.pc as usize;
        let op = u16::from_be_bytes([self.mem[at], self.mem[(at + 1) & 0xFFF]]);
        self.pc = (self.pc + 2) & 0x0FFF;
        let x = ((op >> 8) & 0xF) as usize;
        let y = ((op >> 4) & 0xF) as usize;
        let n = (op & 0xF) as u8;
        let nn = (op & 0xFF) as u8;
        let nnn = op & 0x0FFF;

        match op >> 12 {
            0x0 => match nn {
                0xE0 => self.fb = [[false; WIDTH]; HEIGHT],
                0xEE if self.sp > 0 => {
                    self.sp -= 1;
                    self.pc = self.stack[self.sp];
                }
                _ => {}
            },
            0x1 => self.pc = nnn,
            0x2 => {
                if self.sp < self.stack.len() {
                    self.stack[self.sp] = self.pc;
                    self.sp += 1;
                }
                self.pc = nnn;
            }
            0x3 => {
                if self.v[x] == nn {
                    self.pc += 2;
                }
            }
            0x4 => {
                if self.v[x] != nn {
                    self.pc += 2;
                }
            }
            0x5 => {
                if self.v[x] == self.v[y] {
                    self.pc += 2;
                }
            }
            0x6 => self.v[x] = nn,
            0x7 => {
                let (val, _) = self.v[x].overflowing_add(nn);
                self.v[x] = val;
            }
            0x8 => self.alu(x, y, n),
            0x9 => {
                if self.v[x] != self.v[y] {
                    self.pc += 2;
                }
            }
            0xA => self.i = nnn,
            0xB => {
                let base = if self.quirks.jump_offset {
                    self.v[((nnn >> 8) & 0xF) as usize]
                } else {
                    self.v[0]
                };
                self.pc = (base as u16 + nnn) & 0x0FFF;
            }
            0xC => {
                // xorshift32; documented rule: AND with NN, not 0..NN
                self.rng ^= self.rng << 13;
                self.rng ^= self.rng >> 17;
                self.rng ^= self.rng << 5;
                self.v[x] = (self.rng & u32::from(nn)) as u8;
            }
            0xD => self.draw(x, y, n),
            0xE => match nn {
                0x9E if self.key_down(self.v[x]) => {
                    self.pc += 2;
                }
                0xA1 if !self.key_down(self.v[x]) => {
                    self.pc += 2;
                }
                _ => {}
            },
            0xF => match nn {
                0x07 => self.v[x] = self.delay,
                0x0A => {
                    // Wait for key press: block by not advancing PC until one
                    // is down; store its index in VX.
                    match self.keys.iter().position(|&down| down) {
                        Some(k) => self.v[x] = k as u8,
                        None => self.pc -= 2,
                    }
                }
                0x15 => self.delay = self.v[x],
                0x18 => self.sound = self.v[x],
                0x1E => self.i = (self.i + u16::from(self.v[x])) & 0x0FFF,
                0x29 => self.i = FONT_BASE as u16 + 5 * u16::from(self.v[x]),
                0x55 | 0x65 => {
                    let store = nn == 0x55;
                    let start = self.i as usize;
                    for k in 0..=x {
                        let addr = (start + k) & 0xFFF;
                        if store {
                            self.mem[addr] = self.v[k];
                        } else {
                            self.v[k] = self.mem[addr];
                        }
                    }
                    if self.quirks.load_store_inc {
                        // VIP: I ends at I + X + 1
                        self.i = (self.i + x as u16 + 1) & 0x0FFF;
                    }
                }
                _ => {}
            },
            _ => {}
        }
    }

    fn alu(&mut self, x: usize, y: usize, n: u8) {
        match n {
            0 => self.v[x] = self.v[y],
            1 => {
                self.v[x] |= self.v[y];
                if self.quirks.vf_reset {
                    self.v[0xF] = 0;
                }
            }
            2 => {
                self.v[x] &= self.v[y];
                if self.quirks.vf_reset {
                    self.v[0xF] = 0;
                }
            }
            3 => {
                self.v[x] ^= self.v[y];
                if self.quirks.vf_reset {
                    self.v[0xF] = 0;
                }
            }
            4 => {
                let (sum, carry) = self.v[x].overflowing_add(self.v[y]);
                self.v[x] = sum;
                self.v[0xF] = u8::from(carry);
            }
            5 => {
                let (diff, borrow) = self.v[x].overflowing_sub(self.v[y]);
                self.v[x] = diff;
                self.v[0xF] = u8::from(!borrow);
            }
            6 => {
                if !self.quirks.shift {
                    self.v[x] = self.v[y]; // VIP: VX = VY, then shift
                }
                let lsb = self.v[x] & 1;
                self.v[x] >>= 1;
                self.v[0xF] = lsb;
            }
            7 => {
                let (diff, borrow) = self.v[y].overflowing_sub(self.v[x]);
                self.v[x] = diff;
                self.v[0xF] = u8::from(!borrow);
            }
            _ => {
                if !self.quirks.shift {
                    self.v[x] = self.v[y];
                }
                let msb = self.v[x] >> 7;
                self.v[x] <<= 1;
                self.v[0xF] = msb;
            }
        }
    }

    /// DXYN: XOR sprite at (VX % 64, VY % 32); VF = 1 if any pixel was
    /// cleared. Coordinates wrap; pixels clip (or wrap vertically with the
    /// `wrap` quirk); the row stops at the right edge.
    fn draw(&mut self, x: usize, y: usize, n: u8) {
        let sx = self.v[x] as usize % WIDTH;
        let sy = self.v[y] as usize % HEIGHT;
        self.v[0xF] = 0;
        for row in 0..u16::from(n) {
            let byte = self.mem[((self.i + row) & 0xFFF) as usize];
            let mut ty = sy + row as usize;
            if self.quirks.wrap {
                ty %= HEIGHT;
            } else if ty >= HEIGHT {
                break; // clip at the bottom edge
            }
            for bit in 0..8 {
                let tx = sx + bit;
                if tx >= WIDTH {
                    break; // right edge: stop this row
                }
                if byte & (0x80 >> bit) != 0 {
                    if self.fb[ty][tx] {
                        self.fb[ty][tx] = false;
                        self.v[0xF] = 1;
                    } else {
                        self.fb[ty][tx] = true;
                    }
                }
            }
        }
    }

    fn key_down(&self, key: u8) -> bool {
        (key as usize) < self.keys.len() && self.keys[key as usize]
    }

    /// Advance ~dt_ms of wall time: timers at ~60 Hz, ~500-700 instructions
    /// per second of emulated work (GOAL.md).
    pub fn tick(&mut self, dt_ms: u32) {
        self.timer_ms += dt_ms;
        while self.timer_ms >= TIMER_PERIOD_MS {
            self.timer_ms -= TIMER_PERIOD_MS;
            self.delay = self.delay.saturating_sub(1);
            self.sound = self.sound.saturating_sub(1);
        }
        let steps = dt_ms.saturating_mul(INSTRUCTIONS_PER_SECOND) / 1000;
        for _ in 0..steps {
            self.step();
        }
    }

    pub fn framebuffer(&self) -> [[bool; WIDTH]; HEIGHT] {
        self.fb
    }

    pub fn regs(&self) -> [u8; 16] {
        self.v
    }

    pub fn i(&self) -> u16 {
        self.i
    }

    pub fn pc(&self) -> u16 {
        self.pc
    }

    pub fn delay_timer(&self) -> u8 {
        self.delay
    }

    pub fn sound_timer(&self) -> u8 {
        self.sound
    }

    pub fn set_key(&mut self, key: u8, pressed: bool) {
        if (key as usize) < self.keys.len() {
            self.keys[key as usize] = pressed;
        }
    }

    /// Sound is a tracked flag only (GOAL.md non-goal: sound output).
    pub fn beep(&self) -> bool {
        self.sound > 0
    }
}
