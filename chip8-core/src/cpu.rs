//! Opcode execution (WS3 stub): `run_cycles` advances PC and executes `00E0`
//! (clear screen) and `0000` (nop). Every other opcode arrives one increment
//! at a time (A1+); until then an unimplemented opcode is a nop (PC advances
//! by 2) so the machine keeps making progress instead of stalling.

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

    /// Execute one fetched instruction (WS3 subset).
    fn execute(&mut self, op: u16) {
        match op {
            0x00E0 => {
                for row in self.screen.iter_mut() {
                    row.fill(false);
                }
            }
            0x0000 => {} // nop (0nnn machine-code calls are not supported)
            _ => {}      // unimplemented until A1+; stays a nop
        }
    }
}
