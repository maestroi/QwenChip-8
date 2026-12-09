// Increment 1.4: load_rom reads bytes into memory at 0x200, pc = 0x200.
// Expected values from the CHIP-8 spec (Cowgod): programs start at 0x200,
// max ROM size 3.5K (4096 - 512 = 3584 bytes).

use chip8_core::Emulator;

#[test]
fn load_rom_copies_bytes_and_sets_pc() {
    let bytes: [u8; 6] = [0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC];
    let mut emu = Emulator::new();
    emu.load_rom(&bytes).expect("small ROM loads");
    assert_eq!(emu.pc, 0x200);
    assert_eq!(&emu.memory[0x200..0x206], &bytes);
    // Memory outside the ROM is untouched.
    assert_eq!(emu.memory[0x1FF], 0);
    assert_eq!(emu.memory[0x206], 0);
}

#[test]
fn load_rom_rejects_oversize() {
    let bytes = [0u8; 3585]; // 3584 is the documented max (4K - 512)
    let mut emu = Emulator::new();
    assert!(emu.load_rom(&bytes).is_err());
    // A rejected ROM must not leave partial state behind.
    assert_eq!(emu.pc, 0x200);
    assert_eq!(emu.memory[0x200], 0);
}

#[test]
fn load_rom_max_size_ok() {
    let bytes = [0xABu8; 3584];
    let mut emu = Emulator::new();
    emu.load_rom(&bytes)
        .expect("3584-byte ROM is the documented max");
    assert_eq!(emu.memory[0x200], 0xAB);
    assert_eq!(emu.memory[0x200 + 3583], 0xAB);
}
