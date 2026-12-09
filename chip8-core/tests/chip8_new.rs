use chip8_core::Chip8;

// CHIP-8 spec: 4096 bytes of memory, program loaded starting at 0x200.
#[test]
fn new_has_4096_byte_memory_and_pc_at_0x200() {
    let chip = Chip8::new();
    assert_eq!(chip.memory.len(), 4096);
    assert_eq!(chip.pc, 0x200);
}
