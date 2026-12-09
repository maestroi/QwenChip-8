pub struct Chip8 {
    pub memory: Vec<u8>,
    pub pc: u16,
}

impl Chip8 {
    pub fn new() -> Self {
        Self {
            memory: vec![0; 4096],
            pc: 0x200,
        }
    }
}

impl Default for Chip8 {
    fn default() -> Self {
        Self::new()
    }
}
