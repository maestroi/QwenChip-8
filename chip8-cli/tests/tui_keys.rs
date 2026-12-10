//! B1 2/2: `--tui` must wire stdin bytes through `key_to_chip8` into
//! `Machine::set_key`, so a key press changes the screen. Measured against
//! `roms/6-keypad.ch8` (Timendus keypad test, 2026-12-10): the no-input
//! screen oscillates between two deterministic frames (34 distinct frames
//! in a 4 s run, identical frame sets across runs); a held key stops the
//! oscillation and the ROM advances to a stable key-matrix screen
//! ("123C/456D/789E/A0BF") at RELEASE. So any NEW frame in the tap run
//! proves the key registered, and ending on the stable matrix screen
//! proves the key released.
//!
//! Old code (B1 1/2: `key_to_chip8` exists but `run()` never calls it)
//! leaves keys inert: the tap run's frame set equals the baseline's and
//! this test fails (the red state). The second assert catches stuck keys:
//! a key held forever never leaves the baseline wait frame.

use std::io::{BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const CLEAR_HOME: &str = "\x1b[2J\x1b[H";
const ROM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/6-keypad.ch8");
/// Seconds of no-input run — same length as the tap run so the two frame
/// sets are directly comparable. ROM is fully drawn by ~frame 40 ≈ 0.7 s.
const BASE_SECS: u64 = 3;
/// When the single 'z' tap (→ CHIP-8 key A) is sent in the tap run.
const TAP_AT_MS: u64 = 1000;
/// Total tap-run duration — same as the baseline so the frame sets are
/// directly comparable (only the key effect may add frames). Measured
/// 2026-12-10: press stops the wait-screen oscillation (231/235 lit
/// chars), and the ROM advances to a stable key-matrix screen (106 lit
/// chars, "123C/456D/789E/A0BF") at RELEASE — so reaching that screen
/// proves the key was released (a stuck key never leaves the wait
/// frame, which is a baseline frame).
const TAP_SECS: u64 = 3;

/// Spawn `--tui ROM` with piped stdin/stdout, drain stdout until `secs`
/// elapse (optionally sending one 'z' at `tap_at_ms`), then kill and
/// return the complete frames (split on clear+home, >= 16 lines each).
fn run_frames(secs: u64, tap_at_ms: Option<u64>) -> Vec<String> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .arg("--tui")
        .arg(ROM)
        .stdin(Stdio::piped()) // keep open: no Esc, no EOF
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn --tui");
    let stdout = child.stdout.take().expect("piped stdout");
    let reader = thread::spawn(move || {
        let mut buf = Vec::new();
        BufReader::new(stdout)
            .read_to_end(&mut buf)
            .expect("read stdout");
        buf
    });
    let start = Instant::now();
    if let Some(ms) = tap_at_ms {
        thread::sleep(Duration::from_millis(ms));
        child
            .stdin
            .take()
            .expect("piped stdin")
            .write_all(b"z")
            .expect("write 'z' to stdin");
    }
    while start.elapsed() < Duration::from_secs(secs) {
        thread::sleep(Duration::from_millis(50));
    }
    let pid = child.id();
    let _ = Command::new("kill").arg(pid.to_string()).status();
    let out = reader.join().expect("reader thread");
    let _ = child.wait();
    let text = String::from_utf8_lossy(&out).into_owned();
    text.split(CLEAR_HOME)
        .filter(|f| f.lines().count() >= 16)
        .map(str::to_string)
        .collect()
}

#[test]
fn tui_key_press_changes_screen_and_releases() {
    let base = run_frames(BASE_SECS, None);
    assert!(
        base.len() >= 20,
        "baseline --tui run must print ~60 frames/s (got {} in {}s)",
        base.len(),
        BASE_SECS
    );
    let base_set: std::collections::HashSet<&str> = base.iter().map(String::as_str).collect();

    let tap = run_frames(TAP_SECS, Some(TAP_AT_MS));
    let new_frames: Vec<&str> = tap
        .iter()
        .map(String::as_str)
        .filter(|f| !base_set.contains(f))
        .collect();
    assert!(
        !new_frames.is_empty(),
        "the 'z' tap never changed the screen (every frame equals a baseline frame; keys appear unmapped in run())"
    );

    let last = tap.last().expect("tap run printed no frames");
    assert!(
        !base_set.contains(last.as_str()),
        "the key never released (run ends on a baseline wait frame — stuck key?):\n{last}"
    );
    let tail: Vec<&str> = tap.iter().rev().take(15).map(String::as_str).collect();
    assert!(
        tail.windows(2).all(|w| w[0] == w[1]),
        "after release the screen must settle on the key-matrix screen (last 15 frames not identical — unstable)"
    );
}
