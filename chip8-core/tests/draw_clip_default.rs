// Draw-clip default test (PLAN 2.12c-iii-d-3): per the Timendus quirk quiz
// (see also the header of tests/wrap.rs), without the wrap quirk a DxyN draw
// CLIPS at the screen edges instead of wrapping. The 5-quirks result screen's
// row 4 ("clip") requires this as the DEFAULT behaviour, so the test must not
// touch `emu.quirks` — it asserts the default config clips.

use chip8_core::Emulator;

fn lit(emu: &Emulator, x: u16, y: u16) -> bool {
    emu.display[y as usize * 64 + x as usize]
}

fn count_lit(emu: &Emulator) -> usize {
    emu.display.iter().filter(|p| **p).count()
}

#[test]
fn default_config_clips_at_right_edge() {
    // Vx=62, sprite 0xF0 (11110000): cols 62,63 fit; cols 64,65 must be
    // CLIPPED (wrap mode would put them at cols 0,1).
    let mut emu = Emulator::new();
    emu.memory[0x0300..0x0301].copy_from_slice(&[0xF0]);
    emu.i = 0x0300;
    emu.v[0x5] = 62;
    emu.v[0xA] = 10;
    emu.load_rom(&0xD5A1u16.to_be_bytes()).unwrap();
    // Deliberately NO emu.quirks override: this pins the default.
    emu.step();
    assert!(
        lit(&emu, 62, 10) && lit(&emu, 63, 10),
        "fitting cols must draw"
    );
    assert!(
        !lit(&emu, 0, 10) && !lit(&emu, 1, 10),
        "default config must clip at the right edge, not wrap"
    );
    assert_eq!(count_lit(&emu), 2, "only the two fitting pixels may be lit");
}

#[test]
fn default_config_clips_at_bottom_edge() {
    // Vy=30, sprite rows 0xF0/0x10/0xF0 with n=3: rows 30,31 fit (4+1+4=9 px);
    // row 32 must be CLIPPED (wrap mode would draw it at row 0).
    let mut emu = Emulator::new();
    emu.memory[0x0300..0x0303].copy_from_slice(&[0xF0, 0x10, 0xF0]);
    emu.i = 0x0300;
    emu.v[0x5] = 5;
    emu.v[0xA] = 30;
    emu.load_rom(&0xD5A3u16.to_be_bytes()).unwrap();
    // Deliberately NO emu.quirks override: this pins the default.
    emu.step();
    for x in [5u16, 6, 7, 8] {
        assert!(lit(&emu, x, 30), "row 30 (0xF0) must draw cols 5-8");
    }
    assert!(lit(&emu, 8, 31), "row 31 (0x10) must draw col 8 (bit 3)");
    assert!(
        !lit(&emu, 7, 0),
        "default config must clip at the bottom edge, not wrap"
    );
    assert_eq!(count_lit(&emu), 5, "only the fitting pixels may be lit");
}
