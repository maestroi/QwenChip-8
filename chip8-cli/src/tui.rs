//! Interactive TUI: raw-mode terminal, half-block rendering, Esc exits and
//! restores the terminal. Std-only: raw mode is set via `stty` (no external
//! crates, per GOAL.md).
//!
//! Screen takeover (T1): the whole screen is taken over — the alternate
//! screen buffer (`\x1b[?1049h`) plus a full clear (`\x1b[2J`) on start, and
//! `\x1b[?1049l` on exit so the shell's screen and prompt come back clean.
//! Raw mode has no ONLCR, so every rendered row is carriage-returned; a bare
//! '\n' would wrap rows and misplace them.
//!
//! Key mapping: hex-keypad characters pass through per the 4x4 matrix
//! ('1'..'4' -> 1,2,3,C; 'q'..'r' -> 4,5,6,D; 's','f' -> 8,E; 'z','x','c','v'
//! -> A,0,B,F), plus aliases 'a' -> key 0xA and 'd' -> key 0xD (the paddle
//! keys Br8kout and Danm8ku use). Esc (0x1B) exits.

use std::io::{self, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use chip8_core::cpu::Cpu;
use chip8_core::quirks::Quirks;

use crate::render::half_block_lines;

const FRAME_MS: u32 = 16;
const KEY_TAP_FRAMES: u32 = 8; // one key byte = press, auto-release later

/// Run `stty` with OUR stdin inherited: stty configures the terminal that
/// stdin is attached to. `Command::output()` gives the child a null stdin, so
/// `stty -g` would fail on every terminal (QA, 2026-12-11); spawn with
/// stdin inherited + stdout piped, then wait_with_output, keeps the tty AND
/// captures the saved-settings string (bare spawn() leaks stdout to the tty).
fn stty(args: &[&str]) -> io::Result<String> {
    let child = Command::new("stty")
        .args(args)
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .spawn()?;
    let out = child.wait_with_output()?;
    if !out.status.success() {
        return Err(io::Error::other("stty failed (is stdin a terminal?)"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Map a stdin byte to a CHIP-8 key index (Esc handled by the caller).
pub fn key_from_byte(b: u8) -> Option<u8> {
    match b {
        b'a' => Some(0xA), // Br8kout/Danm8ku paddle aliases
        b'd' => Some(0xD),
        b'1' => Some(0x0),
        b'2' => Some(0x1),
        b'3' => Some(0x2),
        b'4' => Some(0x3),
        b'5' => Some(0x5), // Danm8ku control digit (up); 'w' alias kept
        b'8' => Some(0x8), // Danm8ku control digit (down); 's' alias kept
        b'q' => Some(0x4),
        b'w' => Some(0x5),
        b'e' => Some(0x6),
        b'7' => Some(0x7), // documented hex paddle key (roms/LICENSES.md)
        b'r' => Some(0x7),
        b'9' => Some(0x9), // documented hex paddle key (roms/LICENSES.md)
        b's' => Some(0x8),
        b'f' => Some(0xB),
        b'z' => Some(0xC),
        b'x' => Some(0xD),
        b'c' => Some(0xE),
        b'v' => Some(0xF),
        _ => None,
    }
}

/// Pending auto-release bookkeeping for TUI key taps, extracted from the
/// run loop so the scheduling is unit-testable
/// (chip8-cli/tests/tui_hold_key.rs). One key byte = a press whose
/// auto-release is due KEY_TAP_FRAMES frames later.
#[derive(Default)]
pub struct PendingReleases {
    pending: Vec<(u32 /*due frame*/, u8 /*key*/)>,
}

impl PendingReleases {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a press of `key` at `frame`; its auto-release is due at
    /// frame + KEY_TAP_FRAMES. A re-press of the same key cancels its
    /// pending release and reschedules it, so a held/repeated key stays
    /// down until 8 frames after the LAST byte (the 2026-12-11 [ux] M6
    /// diagnosis: uncancelled per-byte releases toggled held keys off
    /// every 8 frames). Other keys' pending releases are untouched.
    pub fn press(&mut self, frame: u32, key: u8) {
        self.pending.retain(|&(_, k)| k != key);
        self.pending.push((frame + KEY_TAP_FRAMES, key));
    }

    /// Remove and return the keys whose release is due at `frame`.
    pub fn take_due(&mut self, frame: u32) -> Vec<u8> {
        let mut due = Vec::new();
        self.pending.retain(|&(d, k)| {
            if d <= frame {
                due.push(k);
                false
            } else {
                true
            }
        });
        due
    }
}

/// Run the TUI until Esc. The terminal is saved with `stty -g` and restored
/// on every exit path.
pub fn run_tui(rom: &[u8], q: Quirks) -> io::Result<()> {
    let saved = stty(&["-g"])?;
    stty(&["raw", "-echo"])?;
    let mut out = io::stdout();
    // T1 screen takeover: alternate screen buffer + full erase + home, so no
    // shell text remains around or under the game (xterm(7): \x1b[?1049h
    // enters the alternate screen, \x1b[2J erases the display).
    out.write_all(b"\x1b[?1049h\x1b[2J\x1b[H")?;
    out.flush()?;
    let result = run_loop(rom, q);
    // Leave the alternate screen so the shell's own screen (prompt, no
    // leftover glyphs) returns, then restore the saved terminal settings.
    let _ = out.write_all(b"\x1b[?1049l");
    let _ = out.flush();
    let _ = stty(&[saved.as_str()]);
    result
}

fn run_loop(rom: &[u8], q: Quirks) -> io::Result<()> {
    let mut cpu = Cpu::new(rom, q);
    let (tx, rx) = mpsc::channel::<u8>();
    thread::spawn(move || {
        let mut stdin = io::stdin();
        let mut buf = [0u8; 64];
        loop {
            match stdin.read(&mut buf) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    for &b in &buf[..n] {
                        if tx.send(b).is_err() {
                            return;
                        }
                    }
                }
            }
        }
    });

    let mut stdout = io::stdout();
    let mut frame: u32 = 0;
    let mut releases = PendingReleases::new();
    loop {
        while let Ok(b) = rx.try_recv() {
            if b == 0x1B {
                return Ok(()); // Esc: caller restores the terminal
            }
            if let Some(k) = key_from_byte(b) {
                cpu.set_key(k, true);
                releases.press(frame, k);
            }
        }
        for k in releases.take_due(frame) {
            cpu.set_key(k, false);
        }
        cpu.tick(FRAME_MS);
        // T1: raw mode has ONLCR off, so a bare '\n' does NOT return the
        // cursor to column 0 and rows land wrapped/offset — carriage-return
        // every rendered row so each framebuffer row sits at its exact
        // terminal position.
        let body = half_block_lines(&cpu.framebuffer()).replace('\n', "\r\n");
        write!(stdout, "\x1b[H{body}")?;
        stdout.flush()?;
        frame += 1;
        thread::sleep(Duration::from_millis(u64::from(FRAME_MS)));
    }
}
