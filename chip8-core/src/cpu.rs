//! Opcode execution. `run_cycles` advances PC and executes the opcodes that
//! have landed so far: `00E0` (clear), `0000` (nop), the A1 register/memory
//! group `6XNN` (Vx=NN), `7XNN` (Vx+=NN, carry unchanged), `8XY0` (Vx=Vy) and
//! `ANNN` (I=NNN), the A6a bitwise logic `8XY1`/`8XY2`/`8XY3` (Vx = Vx OR/AND/XOR
//! Vy) and the A6b arithmetic `8XY4`/`8XY5`/`8XY7` (add/subtract with VF
//! carry/borrow flags), the A6c shifts `8XY6`/`8XYE` (Vx >>= 1 / <<= 1,
//! VF = bit shifted out, Y ignored — modern default), the A6d random `CXNN`
//! (Vx = random byte AND NN, deterministic xorshift32 source), the A7a timers
//! `FX07`/`FX15`/`FX18` (delay/sound timer + beep flag), and the A2 flow-control group `1NNN` (jump), `2NNN` (call,
//! pushes the return address), `00EE` (return, pops) and `BNNN` (jump to
//! V0+NNN — COSMAC VIP default, documented in `quirks.rs`), and the A3
//! conditionals `3XNN` / `4XNN` / `5XY0` / `9XY0` (skip one instruction),
//! the A8a keypad polling `EX9E`/`EXA1` (skip on key pressed/not pressed),
//! and the A4a drawing default `DXYN` (sprite draw). Every other
//! opcode arrives one increment at a time (A4+); until then an unimplemented
//! opcode is a nop (PC advances by 2) so the machine keeps making progress
//! instead of stalling.

use crate::machine::{Machine, FONT_BASE, STACK_SIZE};

impl Machine {
    /// Execute `cycles` CHIP-8 instructions.
    pub fn run_cycles(&mut self, cycles: u32) {
        for _ in 0..cycles {
            // A8b: an FX0A blocked on a key press halts execution;
            // resume as soon as any key is held, otherwise stop.
            if self.waiting_key {
                if self.keypad.iter().any(|&pressed| pressed) {
                    self.waiting_key = false;
                } else {
                    return;
                }
            }
            let op = self.fetch();
            self.execute(op);
            self.cycles += 1; // B2: observable executed-instruction count
        }
    }

    /// Fetch the big-endian 16-bit instruction at PC and advance PC by 2.
    fn fetch(&mut self) -> u16 {
        let hi = self.memory[self.pc as usize];
        let lo = self.memory[(self.pc + 1) as usize];
        self.pc = self.pc.wrapping_add(2);
        (u16::from(hi) << 8) | u16::from(lo)
    }

    /// Execute one fetched instruction (implemented arms; see module doc).
    fn execute(&mut self, op: u16) {
        match op {
            0x00E0 => {
                for row in self.screen.iter_mut() {
                    row.fill(false);
                }
            }
            0x0000 => {} // nop (0nnn machine-code calls are not supported)
            // 00EE: return from subroutine — pop the last address into PC.
            // Empty stack wraps to the ring top (documented placeholder).
            0x00EE => {
                self.sp = (self.sp + STACK_SIZE - 1) % STACK_SIZE;
                self.pc = self.stack[self.sp];
            }
            // 1NNN: jump to NNN; PC is set directly, no increment after.
            0x1000..=0x1FFF => {
                self.pc = op & 0x0FFF;
            }
            // 2NNN: call the subroutine at NNN — push the return address
            // (PC after the call), then jump.
            0x2000..=0x2FFF => {
                self.stack[self.sp] = self.pc;
                self.sp = (self.sp + 1) % STACK_SIZE;
                self.pc = op & 0x0FFF;
            }
            // 3XNN: skip one instruction if Vx == NN.
            0x3000..=0x3FFF => {
                let x = ((op >> 8) & 0xF) as usize;
                if self.v[x] == (op & 0xFF) as u8 {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            // 4XNN: skip one instruction if Vx != NN.
            0x4000..=0x4FFF => {
                let x = ((op >> 8) & 0xF) as usize;
                if self.v[x] != (op & 0xFF) as u8 {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            // 5XY0: skip one instruction if Vx == Vy. Guard keeps 5XY1..5XYE
            // nops (no such opcodes exist; the guard predates A6a).
            0x5000..=0x5FFF if op & 0x000F == 0 => {
                let x = ((op >> 8) & 0xF) as usize;
                let y = ((op >> 4) & 0xF) as usize;
                if self.v[x] == self.v[y] {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            // 9XY0: skip one instruction if Vx != Vy.
            0x9000..=0x9FFF if op & 0x000F == 0 => {
                let x = ((op >> 8) & 0xF) as usize;
                let y = ((op >> 4) & 0xF) as usize;
                if self.v[x] != self.v[y] {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            // 6XNN: Vx = NN.
            0x6000..=0x6FFF => {
                let x = ((op >> 8) & 0xF) as usize;
                self.v[x] = (op & 0xFF) as u8;
            }
            // 7XNN: Vx += NN (carry flag is not changed).
            0x7000..=0x7FFF => {
                let x = ((op >> 8) & 0xF) as usize;
                self.v[x] = self.v[x].wrapping_add(op as u8);
            }
            // 8XY0: Vx = Vy. Guard keeps 8XYC (unimplemented) a nop.
            0x8000..=0x8FFF if op & 0x000F == 0 => {
                let x = ((op >> 8) & 0xF) as usize;
                let y = ((op >> 4) & 0xF) as usize;
                self.v[x] = self.v[y];
            }
            // A6a bitwise logic: 8XY1 = OR, 8XY2 = AND, 8XY3 = XOR — Vx :=
            // Vx op Vy; Vy is not affected, and VF is left unchanged
            // (documented default: the Timendus guide sets no flag here).
            0x8000..=0x8FFF if matches!(op & 0x000F, 1..=3) => {
                let x = ((op >> 8) & 0xF) as usize;
                let y = ((op >> 4) & 0xF) as usize;
                self.v[x] = match op & 0x000F {
                    0x1 => self.v[x] | self.v[y],
                    0x2 => self.v[x] & self.v[y],
                    _ => self.v[x] ^ self.v[y],
                };
            }
            // A6b arithmetic: 8XY4 = VX += VY (VF = carry: 1 when the
            // result overflows 8 bits, else 0); 8XY5 = VX -= VY and
            // 8XY7 = VX = VY - VX (VF = 1 when there is NO borrow, i.e.
            // minuend >= subtrahend, 0 when it borrows). Vy is never
            // affected — documented semantics per the Timendus guide.
            0x8000..=0x8FFF if matches!(op & 0x000F, 4 | 5 | 7) => {
                let x = ((op >> 8) & 0xF) as usize;
                let y = ((op >> 4) & 0xF) as usize;
                let vx = u16::from(self.v[x]);
                let vy = u16::from(self.v[y]);
                match op & 0x000F {
                    0x4 => {
                        let sum = vx + vy;
                        self.v[x] = sum as u8;
                        self.v[0xF] = (sum > 0xFF) as u8;
                    }
                    0x5 => {
                        self.v[x] = self.v[x].wrapping_sub(self.v[y]);
                        self.v[0xF] = (vx >= vy) as u8;
                    }
                    _ => {
                        self.v[x] = self.v[y].wrapping_sub(self.v[x]);
                        self.v[0xF] = (vy >= vx) as u8;
                    }
                }
            }
            // A6c shifts: 8XY6 = Vx >>= 1, 8XYE = Vx <<= 1; VF is set to
            // the bit shifted out (LSB for the right shift, MSB for the
            // left shift), written last so it wins when x == F. Documented
            // default (Timendus guide, modern CHIP-48/SUPER-CHIP behaviour):
            // Vx shifts in place, Y is ignored — the original COSMAC VIP
            // VX := VY-then-shift variant is the `shift` quirk (wired in D1).
            0x8000..=0x8FFF if matches!(op & 0x000F, 6 | 0xE) => {
                let x = ((op >> 8) & 0xF) as usize;
                let shifted_out = match op & 0x000F {
                    0x6 => {
                        let bit = self.v[x] & 0x01;
                        self.v[x] >>= 1;
                        bit
                    }
                    _ => {
                        let bit = self.v[x] >> 7;
                        self.v[x] <<= 1;
                        bit
                    }
                };
                self.v[0xF] = shifted_out;
            }
            // ANNN: I = NNN.
            0xA000..=0xAFFF => {
                self.i = op & 0x0FFF;
            }
            // BNNN: jump to V0 + NNN (COSMAC VIP original — the project
            // default per PLAN A2; the CHIP-48 plain-NNN reading is the
            // `jump_plain` quirk toggle, unwired until D1).
            0xB000..=0xBFFF => {
                self.pc = u16::from(self.v[0]).wrapping_add(op & 0x0FFF);
            }
            // CXNN: Vx = random byte AND NN (A6d). The random source is
            // the Machine's deterministic xorshift32 stream (documented in
            // machine.rs); the Timendus guide specifies no exact values,
            // only "random ... ANDs it with NN".
            0xC000..=0xCFFF => {
                let x = ((op >> 8) & 0xF) as usize;
                let rand = self.next_rand();
                self.v[x] = rand & (op as u8);
            }
            // DXYN (A4a drawing default + A4b `wrap_clip` quirk): draw an
            // N-row sprite starting at (Vx, Vy), XOR-ed into video memory.
            // Documented default: the START coordinates wrap (`& 63` /
            // `& 31`), the sprite BODY clips at the screen edge, and VF=1
            // iff any pixel was cleared (collision), else VF=0. With the
            // `wrap_clip` quirk set, the body wraps modulo the screen size
            // instead of clipping (wrapped pixels collide like any other).
            // Clipped-off pixels never collide. N=0 draws nothing (VF=0).
            0xD000..=0xDFFF => {
                let x = ((op >> 8) & 0xF) as usize;
                let y = ((op >> 4) & 0xF) as usize;
                let n = (op & 0x000F) as usize;
                let start_x = u16::from(self.v[x]) & 63;
                let start_y = u16::from(self.v[y]) & 31;
                let wrap = self.quirks().wrap_clip;
                let mut collision = false;
                for row in 0..n {
                    let byte = self.memory[self.i.wrapping_add(row as u16) as usize];
                    let mut sy = start_y + row as u16;
                    if sy >= 32 {
                        if wrap {
                            sy %= 32; // wrapped row reappears at the top
                        } else {
                            break; // rows below the screen edge clip away
                        }
                    }
                    for bit in 0..8 {
                        if byte & (0x80 >> bit) != 0 {
                            let mut sx = start_x + bit as u16;
                            if sx >= 64 {
                                if wrap {
                                    sx %= 64; // wrapped column reappears left
                                } else {
                                    continue; // clipped-off pixels never collide
                                }
                            }
                            let px = &mut self.screen[sy as usize][sx as usize];
                            collision |= *px;
                            *px = !*px; // XOR into video memory
                        }
                    }
                }
                self.v[0xF] = u8::from(collision);
            }
            // A9a I-register I/O: FX1E adds VX into the index register
            // ("the index register I will get the value in VX added to
            // it", Timendus guide). I is 16-bit, so the addition wraps;
            // the original VIP did not set VF on overflow (the guide
            // notes some interpreters do — a D1-quirks question, not a
            // default here). FX29 sets I to the address of the font
            // character named by VX — the VIP "took the last nibble of
            // VX and used that as the character"; the 0–F font (5
            // bytes/glyph) lives at FONT_BASE, so I = FONT_BASE +
            // (VX & 0x0F) * 5. The committed corax+ ROM exercises both:
            // `A589 / 6604 / F61E` → I = 0x58D (it later loads 0x58D
            // directly) and `6E08 / FE29` → I = FONT_BASE + 40.
            0xF000..=0xFFFF if matches!(op & 0x00FF, 0x1E | 0x29) => {
                let x = ((op >> 8) & 0xF) as usize;
                match op & 0x00FF {
                    0x1E => self.i = self.i.wrapping_add(u16::from(self.v[x])),
                    _ => self.i = FONT_BASE + u16::from(self.v[x] & 0x0F) * 5,
                }
            }
            // A9b BCD: FX33 stores the three decimal digits of VX at
            // I, I+1, I+2 (Timendus guide's example: VX = 156 -> 1, 5,
            // 6). Digits are VX/100, (VX/10)%10, VX%10. VF, I and the
            // other registers are untouched (the guide leaves the VIP's
            // VF result "undefined" for these ALU instructions).
            0xF000..=0xFFFF if op & 0x00FF == 0x33 => {
                let x = ((op >> 8) & 0xF) as usize;
                let value = self.v[x];
                let digits = [value / 100, (value / 10) % 10, value % 10];
                for (n, digit) in digits.into_iter().enumerate() {
                    let addr = self.i.checked_add(n as u16);
                    if let Some(addr) = addr {
                        if let Some(slot) = self.memory.get_mut(addr as usize) {
                            *slot = digit;
                        }
                    }
                }
            }
            // A9c load/store: FX55 stores V0..=VX at I, I+1, ..., I+X
            // (Timendus guide: "V0 will be stored at the address in I,
            // V1 will be stored in I + 1, and so on, until VX is stored
            // in I + X"). The original COSMAC VIP incremented I while it
            // worked, ending with I = I + X + 1; that increment is this
            // project's default (PLAN A9c 1/3); the `load_store_inc` flag
            // (flag-ON leaves I unchanged) is wired in A9c 3/3 below.
            0xF000..=0xFFFF if op & 0x00FF == 0x55 => {
                let x = ((op >> 8) & 0xF) as usize;
                for n in 0..=x {
                    let addr = self.i.checked_add(n as u16);
                    if let Some(addr) = addr {
                        if let Some(slot) = self.memory.get_mut(addr as usize) {
                            *slot = self.v[n];
                        }
                    }
                }
                // A9c (3/3): `load_store_inc` ON leaves I unchanged (the
                // modern CHIP-48/SUPER-CHIP reading, quirks.rs doc grammar);
                // the default (flag off) keeps the VIP increment.
                if !self.quirks().load_store_inc {
                    self.i = self.i.wrapping_add(x as u16 + 1);
                }
            }
            // A9c (2/3) load: the mirror image — memory I, I+1, ..., I+X
            // is loaded into V0..=VX (Timendus guide; the VIP incremented
            // I while it worked, ending at I + X + 1, the same default as
            // FX55 above; `load_store_inc` is wired in A9c 3/3 below).
            0xF000..=0xFFFF if op & 0x00FF == 0x65 => {
                let x = ((op >> 8) & 0xF) as usize;
                for n in 0..=x {
                    let addr = self.i.checked_add(n as u16);
                    if let Some(addr) = addr {
                        if let Some(slot) = self.memory.get(addr as usize) {
                            self.v[n] = *slot;
                        }
                    }
                }
                // A9c (3/3): `load_store_inc` ON leaves I unchanged (the
                // modern CHIP-48/SUPER-CHIP reading, quirks.rs doc grammar);
                // the default (flag off) keeps the VIP increment.
                if !self.quirks().load_store_inc {
                    self.i = self.i.wrapping_add(x as u16 + 1);
                }
            }
            // A7a timers: FX15 sets the delay timer to Vx, FX18 sets the
            // sound timer to Vx (`beep()` = sound timer above 0, flag only,
            // no sound), FX07 reads the delay timer into Vx. Per the
            // Timendus guide there is no instruction to read the sound
            // timer; FX65 is the A9c (2/3) load arm below. FX0A is the A8b arm
            // below.
            0xF000..=0xFFFF if matches!(op & 0x00FF, 0x07 | 0x15 | 0x18) => {
                let x = ((op >> 8) & 0xF) as usize;
                match op & 0x00FF {
                    0x07 => self.v[x] = self.delay_timer,
                    0x15 => self.delay_timer = self.v[x],
                    _ => self.sound_timer = self.v[x],
                }
            }
            // A8b wait-for-key: FX0A "blocks; it stops executing
            // instructions and waits for key input" (Timendus guide).
            // A key already held completes it immediately (the guide's
            // "unless a key is pressed"); otherwise PC is rewound over
            // the instruction and `run_cycles` halts until a key is
            // held (timers keep decaying via `tick()`/`frame()`). The
            // stored key is the lowest-numbered held key — a documented
            // tie-break the guide leaves unspecified.
            0xF000..=0xFFFF if op & 0x00FF == 0x0A => {
                let x = ((op >> 8) & 0xF) as usize;
                match self.keypad.iter().position(|&pressed| pressed) {
                    Some(key) => self.v[x] = key as u8,
                    None => {
                        self.waiting_key = true;
                        // fetch already advanced PC: rewind so the FX0A
                        // re-executes (and completes) after the press.
                        self.pc = self.pc.wrapping_sub(2);
                    }
                }
            }
            // A8a keypad polling: EX9E skips one instruction if the key
            // named by Vx is pressed, EXA1 skips if it is NOT pressed
            // (Timendus guide: these poll the current keypad state, they
            // do not wait for input — that is FX0A, A8b). The keypad is
            // hexadecimal, so only the low nibble of Vx selects a key;
            // the state lives in `Machine::keypad`, driven by `set_key`.
            // The selector is the LOW BYTE (0xEX9E/0xEXA1 — X is any
            // register nibble; a literal 0xE09E pattern would only match
            // x=0, the documented 8XY/FX dispatch trap).
            0xE000..=0xEFFF if matches!(op & 0x00FF, 0x9E | 0xA1) => {
                let x = ((op >> 8) & 0xF) as usize;
                let pressed = self.keypad[(self.v[x] & 0x0F) as usize];
                if (op & 0x00FF == 0x9E) == pressed {
                    self.pc = self.pc.wrapping_add(2);
                }
            }
            _ => {} // unimplemented (0nnn, remaining EXNN, remaining FXNN); stays a nop
        }
    }
}
