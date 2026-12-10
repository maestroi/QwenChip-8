// chip8-core: CHIP-8 emulation logic (std-only, no unsafe).

/// Instructions per frame (PLAN.md frame semantics; start at 10).
pub const OPS_PER_FRAME: usize = 10;

/// Fixed seed for the CxKK xorshift32 RNG (PLAN 2.6: deterministic runs).
const RNG_SEED: u32 = 0x1337;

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
    /// Logical ops (8xy1/8xy2/8xy3) reset VF to 0 instead of leaving it
    /// untouched — the 5-quirks result screen's row 1 ("vf") state.
    pub logical_vf_reset: bool,
    /// Shift instructions (8xy6/8xyE) shift Vy into Vx (Vx = Vy>>1 / Vy<<1,
    /// VF untouched) instead of shifting Vx into Vx — the 5-quirks result
    /// screen's row 5 ("shift") state; wiring lands in d-4b.
    pub shift_vy_into_vx: bool,
}

impl Default for Quirks {
    fn default() -> Self {
        Self {
            wrap: false,
            shift_vf_reset: false,
            load_store_inc_i: true,
            jump_offset: false,
            logical_vf_reset: false,
            shift_vy_into_vx: false,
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
    /// xorshift32 state for CxKK (Marsaglia 2003); seeded from RNG_SEED.
    rng: u32,
}

impl Default for Emulator {
    fn default() -> Self {
        Self::new()
    }
}

impl Emulator {
    /// Standard 4x5 font glyphs for 0..F (Cowgod spec), MSB = top row.
    const FONT: [u8; 16 * 5] = [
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

    /// Fresh emulator in the documented initial state: pc = 0x200, fontset at
    /// 0x050, everything else zeroed.
    pub fn new() -> Self {
        let mut emu = Self {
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
            rng: RNG_SEED,
        };
        emu.memory[0x050..0x0A0].copy_from_slice(&Self::FONT);
        emu
    }

    /// CLS (opcode 00E0): clear the display (Cowgod spec).
    pub fn clear_display(&mut self) {
        self.display = [false; 64 * 32];
    }

    /// Fetch-decode-execute one instruction: read the big-endian opcode at pc,
    /// advance pc by 2 (wrapping at 0xFFF), then dispatch. Unknown opcodes are
    /// ignored, never panic; the remaining families land in phase 2.
    pub fn step(&mut self) {
        let hi = self.memory[self.pc as usize];
        let lo = self.memory[(self.pc + 1) as usize & 0xFFF];
        self.pc = (self.pc + 2) & 0xFFF;
        let op = u16::from_be_bytes([hi, lo]);
        // Unknown opcodes ignored; the remaining families land in phase 2.
        if op == 0x00E0 {
            self.clear_display();
        } else if op == 0x00EE {
            // 00EE (Cowgod): return from subroutine — pop the stack into pc.
            if self.sp > 0 {
                self.sp -= 1;
                self.pc = self.stack[self.sp];
            }
        } else {
            match op >> 12 {
                0x1 => self.pc = op & 0x0FFF, // 1NNN: jump to NNN
                0x2 => {
                    // 2NNN: push the next instruction's address, then jump.
                    if self.sp < self.stack.len() {
                        self.stack[self.sp] = self.pc;
                        self.sp += 1;
                    }
                    self.pc = op & 0x0FFF;
                }
                0x3 => {
                    // 3xKK (Cowgod): skip the next instruction if Vx == KK.
                    let x = ((op >> 8) & 0xF) as usize;
                    if self.v[x] == (op & 0xFF) as u8 {
                        self.pc = (self.pc + 2) & 0xFFF;
                    }
                }
                0x4 => {
                    // 4xKK (Cowgod): skip the next instruction if Vx != KK.
                    let x = ((op >> 8) & 0xF) as usize;
                    if self.v[x] != (op & 0xFF) as u8 {
                        self.pc = (self.pc + 2) & 0xFFF;
                    }
                }
                0x5 => {
                    // 5xy0 (Cowgod): skip the next instruction if Vx == Vy.
                    let x = ((op >> 8) & 0xF) as usize;
                    let y = ((op >> 4) & 0xF) as usize;
                    if self.v[x] == self.v[y] {
                        self.pc = (self.pc + 2) & 0xFFF;
                    }
                }
                0x6 => self.v[((op >> 8) & 0xF) as usize] = (op & 0xFF) as u8, // 6xKK: Vx = KK
                0x8 => {
                    let x = ((op >> 8) & 0xF) as usize;
                    let y = ((op >> 4) & 0xF) as usize;
                    match op & 0xF {
                        0 => self.v[x] = self.v[y],  // 8xy0: Vx = Vy
                        1 => self.logic_op(x, y, 1), // 8xy1: Vx |= Vy
                        2 => self.logic_op(x, y, 2), // 8xy2: Vx &= Vy
                        3 => self.logic_op(x, y, 3), // 8xy3: Vx ^= Vy
                        5 => {
                            // 8xy5 (Cowgod): Vx -= Vy; VF = 1 if no borrow
                            // (Vx >= Vy). Flag read before Vx is overwritten
                            // so x==F/y==F is exact.
                            let no_borrow = (self.v[x] >= self.v[y]) as u8;
                            self.v[x] = self.v[x].wrapping_sub(self.v[y]);
                            self.v[0xF] = no_borrow;
                        }
                        4 => {
                            // 8xy4 (Cowgod): Vx += Vy; VF = carry (1 iff sum > 0xFF).
                            let sum = u16::from(self.v[x]) + u16::from(self.v[y]);
                            self.v[x] = sum as u8;
                            self.v[0xF] = (sum > 0xFF) as u8;
                        }
                        7 => {
                            // 8xy7 (Cowgod): Vx = Vy - Vx; VF = 1 if no borrow.
                            // Flag read before Vx is overwritten so y==F is exact.
                            let no_borrow = (self.v[y] >= self.v[x]) as u8;
                            self.v[x] = self.v[y].wrapping_sub(self.v[x]);
                            self.v[0xF] = no_borrow;
                        }
                        6 => {
                            // 8xy6 (Cowgod): Vx >>= 1; VF = old LSB, or 0 with
                            // the shift_vf_reset quirk. With shift_vy_into_vx
                            // (5-quirks row 5) the source is Vy: Vx = Vy >> 1,
                            // VF untouched.
                            if self.quirks.shift_vy_into_vx {
                                self.v[x] = self.v[y] >> 1;
                            } else {
                                let lsb = self.v[x] & 1;
                                self.v[x] >>= 1;
                                self.v[0xF] = if self.quirks.shift_vf_reset { 0 } else { lsb };
                            }
                        }
                        0xE => {
                            // 8xyE (Cowgod): Vx <<= 1; VF = old MSB, or 0 with
                            // the shift_vf_reset quirk. With shift_vy_into_vx
                            // the source is Vy: Vx = Vy << 1, VF untouched.
                            if self.quirks.shift_vy_into_vx {
                                self.v[x] = self.v[y] << 1;
                            } else {
                                let msb = self.v[x] >> 7;
                                self.v[x] <<= 1;
                                self.v[0xF] = if self.quirks.shift_vf_reset { 0 } else { msb };
                            }
                        }
                        _ => {} // nibbles 8-D do not exist in CHIP-8
                    }
                }
                0x7 => {
                    // 7xKK (Cowgod): Vx += KK, 8-bit wrap, VF untouched.
                    let x = ((op >> 8) & 0xF) as usize;
                    self.v[x] = self.v[x].wrapping_add((op & 0xFF) as u8);
                }
                0x9 => {
                    // 9xy0 (Cowgod): skip the next instruction if Vx != Vy.
                    let x = ((op >> 8) & 0xF) as usize;
                    let y = ((op >> 4) & 0xF) as usize;
                    if self.v[x] != self.v[y] {
                        self.pc = (self.pc + 2) & 0xFFF;
                    }
                }
                0xA => self.i = op & 0x0FFF, // Annn: I = NNN
                0xB => {
                    // Bnnn (Cowgod): jump to NNN; with the SCHIP jump_offset
                    // quirk the target is NNN + V0.
                    let nnn = op & 0x0FFF;
                    self.pc = if self.quirks.jump_offset {
                        (nnn + u16::from(self.v[0])) & 0xFFF
                    } else {
                        nnn
                    };
                }
                0xC => {
                    // CxKK (Cowgod): Vx = random & KK. RNG = xorshift32 state
                    // (Marsaglia 2003), fixed seed so runs are reproducible.
                    let x = ((op >> 8) & 0xF) as usize;
                    let mut s = self.rng;
                    s ^= s << 13;
                    s ^= s >> 17;
                    s ^= s << 5;
                    self.rng = s;
                    self.v[x] = (s & u32::from(op & 0xFF)) as u8;
                }
                0xD => {
                    // DxyN (Cowgod): XOR the sprite at I onto the screen at
                    // (V[x], V[y]); VF=1 iff a pixel flips 1->0. Wrap mode
                    // wraps around the edges; clip mode drops overflow.
                    let x = self.v[((op >> 8) & 0xF) as usize] as u16;
                    let y = self.v[((op >> 4) & 0xF) as usize] as u16;
                    let height = op & 0xF;
                    let mut collision = false;
                    for row in 0..height {
                        let py = y + row;
                        if !self.quirks.wrap && py >= 32 {
                            break; // clip rows past the bottom edge
                        }
                        let sprite = self.memory[(self.i + row) as usize & 0xFFF];
                        for col in 0..8 {
                            let px = x + col as u16;
                            if !self.quirks.wrap && px >= 64 {
                                break; // clip columns past the right edge
                            }
                            if sprite & (0x80 >> col) != 0 {
                                let idx = (py % 32) as usize * 64 + (px % 64) as usize;
                                collision |= self.display[idx];
                                self.display[idx] = !self.display[idx];
                            }
                        }
                    }
                    self.v[0xF] = collision as u8;
                }
                0xE => {
                    // E99E / ExA1 (Cowgod): skip the next instruction when the
                    // key named by Vx is pressed (9E) / not pressed (A1).
                    let x = ((op >> 8) & 0xF) as usize;
                    let pressed = self.keys[self.v[x] as usize & 0xF];
                    let skip = match op & 0xFF {
                        0x9E => pressed,
                        0xA1 => !pressed,
                        _ => false,
                    };
                    if skip {
                        self.pc = (self.pc + 2) & 0xFFF;
                    }
                }
                0xF => {
                    let x = ((op >> 8) & 0xF) as usize;
                    match op & 0xFF {
                        0x07 => self.v[x] = self.dt, // FX07: Vx = delay timer
                        0x33 => {
                            // FX33: BCD of Vx at I, I+1, I+2 (Cowgod).
                            let v = self.v[x];
                            self.memory[self.i as usize & 0xFFF] = v / 100;
                            self.memory[(self.i as usize + 1) & 0xFFF] = v / 10 % 10;
                            self.memory[(self.i as usize + 2) & 0xFFF] = v % 10;
                        }
                        0x0A => {
                            // FX0A (Cowgod): wait for a key press and store it
                            // in Vx. With no key down, rewind pc so the
                            // instruction retries on a later frame (headless
                            // "block"); lowest pressed key number wins.
                            match self.keys.iter().position(|&k| k) {
                                Some(k) => self.v[x] = k as u8,
                                None => self.pc = (self.pc.wrapping_sub(2)) & 0xFFF,
                            }
                        }
                        0x15 => {
                            // FX15: delay timer = Vx, sound timer = Vx.
                            self.dt = self.v[x];
                            self.st = self.v[x];
                            self.sound = self.st != 0; // M6: beep flag tracks the sound timer
                        }
                        0x18 => {
                            // FX18: sound timer = Vx (drives the M6 beep flag).
                            self.st = self.v[x];
                            self.sound = self.st != 0;
                        }
                        0x1E => self.i = (self.i + self.v[x] as u16) & 0xFFF, // FX1E: I += Vx
                        0x29 => self.i = 0x050 + self.v[x] as u16 * 5, // FX29: I = font sprite for Vx
                        0x55 | 0x65 => {
                            // FX55/FX65 (Cowgod): store/load V0..Vx to/from
                            // memory at I; SCHIP quirk advances I by x+1.
                            let store = op & 0xFF == 0x55;
                            for k in 0..=x {
                                let addr = (self.i as usize + k) & 0xFFF;
                                if store {
                                    self.memory[addr] = self.v[k];
                                } else {
                                    self.v[k] = self.memory[addr];
                                }
                            }
                            if self.quirks.load_store_inc_i {
                                self.i = (self.i + x as u16 + 1) & 0xFFF;
                            }
                        }
                        _ => {} // other Fxxx ignored until phase 2 lands them
                    }
                }
                _ => {}
            }
        }
    }

    /// Run one frame: at most OPS_PER_FRAME instructions, plus one dt/st tick
    /// per frame (Cowgod reference: the delay and sound timers count down).
    /// A DxyN draw ends the frame immediately (v-blank throttle): the
    /// 5-quirks get-frames-per-second loop needs 30 <= frames-per-iteration
    /// < 36 for its 30-draw iteration, which plain 10-instruction frames
    /// cannot hit (NOTES 2.12c-iii-d-5a-i-2).
    pub fn run_frame(&mut self) {
        self.dt = self.dt.saturating_sub(1);
        self.st = self.st.saturating_sub(1);
        for _ in 0..OPS_PER_FRAME {
            let op = u16::from_be_bytes([
                self.memory[self.pc as usize],
                self.memory[(self.pc + 1) as usize & 0xFFF],
            ]);
            self.step();
            if op >> 12 == 0xD {
                break;
            }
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

    /// 8xy1/8xy2/8xy3 (Cowgod): Vx |= / &= / ^= Vy, VF untouched by default;
    /// with the logical_vf_reset quirk VF is cleared afterwards (5-quirks row 1).
    fn logic_op(&mut self, x: usize, y: usize, nibble: u8) {
        match nibble {
            1 => self.v[x] |= self.v[y],
            2 => self.v[x] &= self.v[y],
            _ => self.v[x] ^= self.v[y],
        }
        if self.quirks.logical_vf_reset && x != 0xF {
            self.v[0xF] = 0;
        }
    }
}

/// One scripted input event for `--input keys.txt` (3.1a): key press or
/// release scheduled at a frame boundary.
pub struct ScriptEvent {
    pub frame: u64,
    pub key: u8,
    pub press: bool,
}

/// Parse a scripted input file: one `frame key press|release` per line
/// (key = hex digit 0-f); blank lines are skipped, anything else is an error.
pub fn parse_key_script(input: &str) -> Result<Vec<ScriptEvent>, String> {
    let mut events = Vec::new();
    for (n, line) in input.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() != 3 {
            return Err(format!(
                "line {}: expected 'frame key press|release', got '{}'",
                n + 1,
                line.trim()
            ));
        }
        let frame: u64 = fields[0]
            .parse()
            .map_err(|_| format!("line {}: bad frame '{}'", n + 1, fields[0]))?;
        let key = u8::from_str_radix(fields[1], 16)
            .ok()
            .filter(|k| *k < 16)
            .ok_or_else(|| {
                format!(
                    "line {}: key must be a hex digit 0-f, got '{}'",
                    n + 1,
                    fields[1]
                )
            })?;
        let press = match fields[2] {
            "press" => true,
            "release" => false,
            other => return Err(format!("line {}: bad action '{}'", n + 1, other)),
        };
        events.push(ScriptEvent { frame, key, press });
    }
    Ok(events)
}
