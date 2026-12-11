//! Ground truth for the danm8ku title screen (PLAN re-verify item): the ROM
//! must put its title on screen within 60 frames of headless run.
//!
//! Reference: chip8Archive `src/danm8ku/title.gif` frame 0 (the archive's own
//! recording of the game under Octo), rows 0x0B..0x14 — the "DANM8KU" word
//! drawn by the startup grid loop at 0x02CA. The masks below were extracted
//! from that reference image (one bit per pixel, bit x = column x); they are
//! NOT recorded from this emulator's output. Row 0x14 needs ~8 instructions
//! more than a 60-frame window provides at the default speed, so the ratchet
//! tolerates a few mismatched pixels (starfield XOR toggles, that row).
use chip8_core::cpu::Cpu;
use chip8_core::quirks::Quirks;

/// Reference title band, rows 0x0B..0x14, from chip8Archive title.gif frame 0.
const REF_BAND: [u64; 10] = [
    0x00019E000630307C,
    0x30D9BF04C638307C,
    0x30DFB30EE73878C4,
    0x30CFBF1FF378F884,
    0x30C3BF1BB378D984,
    0x38C7B3BBBB79FD84,
    0x19CFB1B39BF9FCC4,
    0x1F9FB9B39BDB8EFC,
    0x0F199FB39B9B063C,
    0x00001F0000000000,
];

fn band_masks(fb: &[[bool; 64]; 32]) -> [u64; 10] {
    let mut out = [0u64; 10];
    for (i, row) in fb.iter().enumerate().skip(0x0B).take(10) {
        for (x, &on) in row.iter().enumerate() {
            if on {
                out[i - 0x0B] |= 1u64 << x;
            }
        }
    }
    out
}

#[test]
fn danm8ku_title_renders_within_60_frames() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/danm8ku.ch8"))
        .expect("roms/danm8ku.ch8 fixture missing");
    let mut cpu = Cpu::new(&rom, Quirks::game_defaults());
    for _ in 0..60 {
        cpu.tick(16);
    }
    let fb = cpu.framebuffer();
    let total: usize = fb.iter().flat_map(|r| r.iter()).filter(|&&b| b).count();
    // PLAN check floor: >100 non-zero PPM bytes means >=30 on-pixels.
    assert!(
        total >= 30,
        "frame 60 too sparse for the title: {} px",
        total
    );
    let mismatch: u32 = band_masks(&fb)
        .iter()
        .zip(REF_BAND.iter())
        .map(|(ours, ref_)| (ours ^ ref_).count_ones())
        .sum();
    assert!(
        mismatch <= 8,
        "title band deviates from the reference title.gif: {} mismatched px",
        mismatch
    );
}
