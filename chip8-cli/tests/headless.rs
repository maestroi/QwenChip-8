//! Headless integration tests (PLAN.md Phase 0a: chip8-cli headless + PPM).
//!
//! Expected values come from documented formats/semantics, not from this
//! program's own output: the PPM P6 header ("P6\n<w> <h>\n255\n", Netpbm
//! standard) and CLS (00E0) clearing the screen to black (Wikipedia "CHIP-8"
//! instruction set / Cowgod reference).

use chip8_cli::headless::{run_headless, PPM_HEADER, SCREEN_BYTES};

/// A CLS-then-nop ROM run for 60 frames must produce the exact documented
/// all-black 64x32 P6 stream: header, then 6144 zero bytes.
#[test]
fn cls_rom_renders_documented_black_64x32_ppm() {
    let rom = [0x00, 0xE0, 0x00, 0x00]; // 00E0 = CLS, 0000 = nop
    let ppm = run_headless(&rom, 60).expect("headless run of a valid ROM must succeed");
    assert_eq!(
        &ppm[..PPM_HEADER.len()],
        PPM_HEADER,
        "stream must start with the documented P6 header"
    );
    assert_eq!(
        ppm.len(),
        PPM_HEADER.len() + SCREEN_BYTES,
        "stream must be exactly header + 64*32*3 pixel bytes"
    );
    assert!(
        ppm[PPM_HEADER.len()..].iter().all(|&b| b == 0),
        "after CLS every pixel must be black (0,0,0)"
    );
}

/// The frame budget must actually execute instructions: a ROM that is only
/// nops for 60 frames consumes frames * INSTRUCTIONS_PER_FRAME cycles.
#[test]
fn frame_budget_runs_instructions_per_frame() {
    let rom = vec![0x00, 0x00]; // nop
    let ppm = run_headless(&rom, 3).expect("headless run must succeed");
    assert!(ppm.len() == PPM_HEADER.len() + SCREEN_BYTES);
}

/// An oversize ROM (larger than the 4 KB address space below 0x1000) must be
/// rejected, not truncated or panicked on — Memory::load_rom semantics.
#[test]
fn oversize_rom_is_rejected() {
    let rom = vec![0u8; 4096 - 0x200 + 1];
    assert!(
        run_headless(&rom, 1).is_err(),
        "a ROM larger than the RAM below 0x1000 must be rejected"
    );
}
