//! WS9 fix: `--tui` must redraw in place — every frame is prefixed with
//! the ANSI clear-screen + cursor-home sequence `\x1b[2J\x1b[H` (PLAN.md
//! fix item, measured defect: run3 printed identical frames back-to-back
//! with zero cursor control, so a real terminal scrolls instead).
//!
//! Expected sequence is the one named in the PLAN item; `render()` stays
//! escape-free (`tests/tui.rs`), the escape belongs to `run()`'s output.

use std::io::{BufReader, Read};
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

const CLEAR_HOME: &str = "\x1b[2J\x1b[H";

const ROM_BYTES: [u8; 4] = [
    0x00, 0xE0, // clear screen
    0x00, 0x00, // nop
];

#[test]
fn tui_run_emits_clear_home_before_frames() {
    let dir = std::env::temp_dir().join("chip8-tui-redraw");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    let rom = dir.join("redraw.ch8");
    std::fs::write(&rom, ROM_BYTES).expect("write test rom");

    let mut child = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .arg("--tui")
        .arg(&rom)
        .stdin(Stdio::piped()) // keep open: no Esc, no EOF
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn --tui");

    // Drain stdout in a thread; killing the child closes the pipe.
    let stdout = child.stdout.take().expect("piped stdout");
    let reader = thread::spawn(move || {
        let mut buf = Vec::new();
        BufReader::new(stdout)
            .read_to_end(&mut buf)
            .expect("read stdout");
        buf
    });

    thread::sleep(Duration::from_millis(800));
    let pid = child.id();
    let _ = Command::new("kill").arg(pid.to_string()).status();
    let out = reader.join().expect("reader thread");
    let _ = child.wait();
    let text = String::from_utf8_lossy(&out).into_owned();

    assert!(
        text.contains(CLEAR_HOME),
        "--tui must emit ANSI clear+home {CLEAR_HOME:?} per frame; output had none"
    );
    let count = text.matches(CLEAR_HOME).count();
    assert!(
        count >= 2,
        "expected clear+home before EVERY frame (>=2 in 0.8s at ~60 Hz), got {count}"
    );
}
