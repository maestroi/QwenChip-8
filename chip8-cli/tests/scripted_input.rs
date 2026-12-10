//! WS7 scripted input: `--input keys.txt` lines `<frame> <key> <press|release>`
//! are applied via `Machine::set_key` before that frame runs.
//!
//! The ROM polls FX0A (wait for a key, store its number in V0) then draws a
//! one-byte sprite at (V0, 1). Per the Timendus guide FX0A stores the
//! pressed key's number, so holding key `1` from frame 0 must draw the
//! 0xFF sprite row starting at (1,1) — 8 lit pixels; with no scripted input
//! the ROM waits forever and the screen stays blank.

use std::process::Command;

const ROM_BYTES: [u8; 13] = [
    0xF0, 0x0A, // FX0A: V0 = held key (waits until one is held)
    0x61, 0x01, // V1 = 1
    0xA2, 0x0C, // I = 0x20C (the sprite byte below)
    0xD0, 0x11, // draw a 1-byte sprite at (V0, V1)
    0x10, 0x0A, // jump to 0x20A
    0x10, 0x0A, // self-loop (halt)
    0xFF, // sprite byte at 0x20C
];

fn scratch_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("chip8-ws7-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

/// Lit pixels (x, y) of a P3 screenshot, in row-major order.
fn lit_pixels(ppm: &std::path::Path) -> Vec<(u32, u32)> {
    let data = std::fs::read(ppm).expect("screenshot file was written");
    let text = String::from_utf8_lossy(&data);
    let toks: Vec<&str> = text.split_whitespace().collect();
    assert_eq!(&toks[..4], ["P3", "64", "32", "255"], "bad PPM header");
    let mut lit = Vec::new();
    for (idx, t) in toks[4..].iter().step_by(3).enumerate() {
        let v: u32 = t
            .parse()
            .unwrap_or_else(|_| panic!("non-numeric sample {t}"));
        if v == 255 {
            lit.push((idx as u32 % 64, idx as u32 / 64));
        }
    }
    lit
}

fn write_fixtures(
    dir: &std::path::Path,
    keys_text: &str,
) -> (std::path::PathBuf, std::path::PathBuf) {
    let rom = dir.join("keypoll.ch8");
    std::fs::write(&rom, ROM_BYTES).expect("write test rom");
    let keys = dir.join("keys.txt");
    std::fs::write(&keys, keys_text).expect("write keys file");
    (rom, keys)
}

#[test]
fn scripted_press_draws_key_pixel() {
    let dir = scratch_dir("press");
    let (rom, keys) = write_fixtures(&dir, "0 1 press\n");

    // Baseline: no scripted input — FX0A waits forever, screen stays blank.
    let blank = dir.join("blank.ppm");
    let st = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "3", "--screenshot"])
        .arg(&blank)
        .arg(&rom)
        .status()
        .expect("failed to run chip8-cli");
    assert!(st.success(), "baseline run exited {st}");
    assert!(
        lit_pixels(&blank).is_empty(),
        "no input must leave the screen blank"
    );

    // Scripted: key 1 held from frame 0 — FX0A stores 1, pixel (1,1) lights.
    let out = dir.join("out.ppm");
    let st = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "3", "--screenshot"])
        .arg(&out)
        .args(["--input"])
        .arg(&keys)
        .arg(&rom)
        .status()
        .expect("failed to run chip8-cli");
    assert!(st.success(), "run with --input exited {st}");
    assert_eq!(
        lit_pixels(&out),
        vec![
            (1, 1),
            (2, 1),
            (3, 1),
            (4, 1),
            (5, 1),
            (6, 1),
            (7, 1),
            (8, 1)
        ],
        "key 1 press must draw the 0xFF sprite row at (1,1) — 8 pixels"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn scripted_input_rejects_malformed_keys_file() {
    let dir = scratch_dir("bad");
    let (rom, keys) = write_fixtures(&dir, "0 1 sideways\n");
    let out = dir.join("out.ppm");
    let st = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "3", "--screenshot"])
        .arg(&out)
        .args(["--input"])
        .arg(&keys)
        .arg(&rom)
        .output()
        .expect("failed to run chip8-cli");
    assert!(
        !st.status.success(),
        "a malformed keys file must exit non-zero"
    );
    let err = String::from_utf8_lossy(&st.stderr);
    assert!(
        err.contains("bad keys line"),
        "stderr should name the bad line, got: {err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
