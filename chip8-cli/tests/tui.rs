//! WS6a TUI rendering: `--tui ROM` prints the framebuffer as unicode
//! half-block lines to stdout — one character covers two pixel rows
//! (top/bottom), 16 lines of 64 chars per frame, one frame per tick.
//!
//! Expected pixels are spec-derived (Timendus guide, the same basis as
//! `tests/scripted_input.rs`): a 1-row 0xFF sprite drawn at (V0,V1) =
//! (1,2) lights pixels (1,2)..(8,2). Pixel row 2 is the TOP half of
//! character line 1 (lines cover rows 0-1, 2-3, ...), so line 1 must be
//! `' '` + 8x `'▀'` + 55x `' '` and every other line blank.

use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

const ROM_BYTES: [u8; 11] = [
    0x00, 0xE0, // clear screen
    0x60, 0x01, // V0 = 1 (sprite x)
    0x61, 0x02, // V1 = 2 (sprite y)
    0xA2, 0x0A, // I = 0x20A (the sprite byte below)
    0xD0, 0x11, // draw a 1-row sprite at (V0, V1)
    0xFF, // sprite byte at 0x20A
];

#[test]
fn tui_renders_half_block_frame() {
    let dir = std::env::temp_dir().join("chip8-ws6a");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    let rom = dir.join("sprite.ch8");
    std::fs::write(&rom, ROM_BYTES).expect("write test rom");

    let mut child = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .arg("--tui")
        .arg(&rom)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .expect("failed to run chip8-cli --tui");

    let stdout = child.stdout.take().expect("piped stdout");
    let mut lines = BufReader::new(stdout).lines();
    let mut frame: Vec<String> = Vec::new();
    for _ in 0..16 {
        match lines.next() {
            Some(Ok(line)) => frame.push(line),
            other => {
                let _ = child.kill();
                panic!("--tui must render 16 half-block lines, got {other:?}");
            }
        }
    }
    drop(lines);
    let _ = child.kill();
    let _ = child.wait();

    // run() prefixes every frame with ANSI clear+home (WS9 redraw fix);
    // the frame CONTENT must stay escape-free — strip the prefix here.
    if let Some(rest) = frame[0].strip_prefix("\x1b[2J\x1b[H") {
        frame[0] = rest.to_string();
    }

    let expected: Vec<String> = (0..16)
        .map(|i| {
            if i == 1 {
                format!(" {}{}", "▀".repeat(8), " ".repeat(55))
            } else {
                " ".repeat(64)
            }
        })
        .collect();
    assert_eq!(
        frame, expected,
        "--tui frame 1 must show the 0xFF sprite row at (1,2) as half-blocks"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
