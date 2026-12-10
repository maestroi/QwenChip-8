//! Opcode execution. `run_cycles` advances PC and executes the opcodes that
//! have landed so far: `00E0` (clear), `0000` (nop) and the A1 register/memory
//! group `6XNN` (Vx=NN), `7XNN` (Vx+=NN, carry unchanged), `8XY0` (Vx=Vy) and
//! `ANNN` (I=NNN). Every other opcode arrives one increment at a time (A2+);
//! until then an unimplemented opcode is a nop (PC advances by 2) so the
//! machine keeps making progress instead of stalling.

use crate::machine::Machine;

impl Machine {
    /// Execute `cycles` CHIP-8 instructions.
    pub fn run_cycles(&mut self, cycles: u32) {
        for _ in 0..cycles {
            let op = self.fetch();
            self.execute(op);
        }
    }

    /// Fetch the big-endian 16-bit instruction at PC and advance PC by 2.
    fn fetch(&mut self) -> u16 {
        let hi = self.memory[self.pc as usize];
        let lo = self.memory[(self.pc + 1) as usize];
        self.pc = self.pc.wrapping_add(2);
        (u16::from(hi) << 8) | u16::from(lo)
    }

    /// Execute one fetched instruction (00E0/0000 + A1 group so far).
    fn execute(&mut self, op: u16) {
        match op {
            0x00E0 => {
                for row in self.screen.iter_mut() {
                    row.fill(false);
                }
            }
            0x0000 => {} // nop (0nnn machine-code calls are not supported)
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
            // 8XY0: Vx = Vy. Guard keeps 8XY1..8XYE nops until A6.
            0x8000..=0x8FFF if op & 0x000F == 0 => {
                let x = ((op >> 8) & 0xF) as usize;
                let y = ((op >> 4) & 0xF) as usize;
                self.v[x] = self.v[y];
            }
            // ANNN: I = NNN.
            0xA000..=0xAFFF => {
                self.i = op & 0x0FFF;
            }
            _ => {} // unimplemented until A2+; stays a nop
        }
    }
}
