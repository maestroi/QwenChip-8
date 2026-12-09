// Increment 3.1b: `--input keys.txt` — the emulator applies scripted
// press/release at the right frame. Test ROM (at 0x200): V0=1, E09E loop
// while key V0 is NOT pressed (key ops read the key number from Vx, LESSONS),
// then I=0x050, D005 draws the font glyph '0' (F0 90 90 90 F0 = 14 lit px)
// exactly once, then 120A self-jumps (no redraw: DxyN XORs, so re-drawing
// the same sprite would toggle it off). Frames are 0-based; events with
// frame == f apply before frame f's instructions run.
use std::process::{Command, Output};

const ROM: [u8; 12] = [
    0x60, 0x01, // 6001: V0 = 1 (key number)
    0xE0, 0x9E, // E09E: skip if key V0 pressed
    0x12, 0x02, // 1202: loop
    0xA0, 0x50, // A050: I = font glyph '0'
    0xD0, 0x05, // D005: draw 5 rows at (0,0)
    0x12, 0x0A, // 120A: self-jump (draw exactly once)
];

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(args)
        .output()
        .expect("failed to execute chip8-cli")
}

fn lit_px(ppm: &str) -> usize {
    let bytes = std::fs::read(ppm).expect("read screenshot");
    assert_eq!(&bytes[..13], b"P6\n64 32\n255\n");
    bytes[13..].chunks(3).filter(|px| px[0] != 0).count()
}

fn scenario(name: &str, script: &str, frames: &str) -> (Output, String) {
    let dir = std::env::temp_dir();
    let rom = dir.join(format!("chip8-3.1b-{name}.ch8"));
    let keys = dir.join(format!("chip8-3.1b-{name}.txt"));
    let ppm = dir.join(format!("chip8-3.1b-{name}.ppm"));
    std::fs::write(&rom, ROM).expect("write test rom");
    std::fs::write(&keys, script).expect("write test script");
    let out = run(&[
        "--frames",
        frames,
        "--screenshot",
        ppm.to_str().unwrap(),
        "--input",
        keys.to_str().unwrap(),
        rom.to_str().unwrap(),
    ]);
    (out, ppm.to_str().unwrap().to_string())
}

#[test]
fn press_at_frame_zero_draws_glyph() {
    let (out, ppm) = scenario("press0", "0 1 press\n", "10");
    assert!(out.status.success(), "exit 0, got {:?}", out.status.code());
    assert_eq!(lit_px(&ppm), 14, "glyph '0' drawn once key 1 is pressed");
}

#[test]
fn press_after_run_window_stays_blank() {
    let (out, ppm) = scenario("late", "50 1 press\n", "10");
    assert!(out.status.success(), "exit 0, got {:?}", out.status.code());
    assert_eq!(
        lit_px(&ppm),
        0,
        "frame-50 press must not fire within 10 frames"
    );
}

#[test]
fn press_at_frame_five_draws_from_frame_five() {
    let (out, ppm) = scenario("press5", "5 1 press\n", "10");
    assert!(out.status.success(), "exit 0, got {:?}", out.status.code());
    assert_eq!(lit_px(&ppm), 14, "frame-5 press fires at the right frame");
}

#[test]
fn release_does_not_erase_the_screen() {
    let (out, ppm) = scenario("release", "0 1 press\n3 1 release\n", "10");
    assert!(out.status.success(), "exit 0, got {:?}", out.status.code());
    assert_eq!(lit_px(&ppm), 14, "glyph stays drawn after release");
}

#[test]
fn no_input_key_stays_blank() {
    let (out, ppm) = scenario("none", "", "10");
    assert!(out.status.success(), "exit 0, got {:?}", out.status.code());
    assert_eq!(lit_px(&ppm), 0, "empty script leaves the ROM waiting");
}

#[test]
fn bad_script_fails() {
    let (out, _ppm) = scenario("bad", "not a script\n", "10");
    assert!(!out.status.success(), "bad script must exit nonzero, got 0");
}
