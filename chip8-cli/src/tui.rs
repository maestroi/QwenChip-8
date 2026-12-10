//! WS6a/WS6b TUI: draw `Machine::screen()` as unicode half-block lines
//! to stdout, one frame per ~16 ms tick. Raw terminal via `stty`
//! subprocesses (std-only, no crates): settings are saved with `stty -g`
//! and restored when the loop ends; Esc (0x1B) on stdin exits cleanly.
//! If stdin is not a tty the `stty` calls fail and are ignored.

use std::io::{self, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use chip8_core::{Machine, Quirks};

const ESC: u8 = 0x1B;

/// Frames a key stays held after its last press event before it is
/// auto-released (catches stuck keys). Terminal auto-repeat resets the
/// counter, so a physically held key (br8kout paddles) stays held; a
/// single tap clears after ~30 frames (~0.5 s) so indicators disappear.
const KEY_HOLD_FRAMES: u32 = 30;

/// Map one terminal stdin byte to a CHIP-8 keypad key (0–F).
/// QWERTY-left mirrors the VIP hex grid (Timendus guide):
/// `1234`→`123C`, `QWER`→`456D`, `ASDF`→`789E`, `ZXCV`→`A0BF`, so
/// br8kout's paddles are 'a'→7 and 'd'→9 — measured headless on
/// roms/br8kout.ch8 (2026-12-10): key 7=left, 9=right (~1px/frame, wraps
/// edges; hex A/D do nothing, so roms/LICENSES.md's "paddle: A and D"
/// describes the keyboard, not this ROM). Esc and
/// every other byte map to None (Esc is reserved for exit in `run()`).
pub fn key_to_chip8(b: u8) -> Option<u8> {
    Some(match b {
        b'1' => 0x1,
        b'2' => 0x2,
        b'3' => 0x3,
        b'4' => 0xC,
        b'q' => 0x4,
        b'w' => 0x5,
        b'e' => 0x6,
        b'r' => 0xD,
        b'a' => 0x7,
        b's' => 0x8,
        b'd' => 0x9,
        b'f' => 0xE,
        b'z' => 0xA,
        b'x' => 0x0,
        b'c' => 0xB,
        b'v' => 0xF,
        _ => return None,
    })
}

/// Render one 64x32 framebuffer as 16 lines of 64 unicode half-block
/// characters. Each character covers two pixel rows (top, bottom):
/// `█` both lit, `▀` top only, `▄` bottom only, ` ` neither.
pub fn render(screen: &[[bool; 64]; 32]) -> String {
    let mut out = String::with_capacity(16 * 65);
    for pair in screen.chunks(2) {
        let (top, bottom) = (&pair[0], &pair[1]);
        for x in 0..64 {
            out.push(match (top[x], bottom[x]) {
                (true, true) => '█',
                (true, false) => '▀',
                (false, true) => '▄',
                (false, false) => ' ',
            });
        }
        out.push('\n');
    }
    out
}

/// Run the TUI: one `Machine::frame()` per tick (~16 ms), printing the
/// rendered screen each tick prefixed with ANSI clear+home (`\x1b[2J\x1b[H`)
/// so it redraws in place. Enters raw-ish terminal mode via `stty`
/// (non-canonical, no echo; a no-op when stdin is not a tty), exits
/// cleanly on Esc from stdin, and restores the saved terminal settings
/// on every exit path. Also stops when stdout closes (piped reader gone).
/// Stdin bytes are mapped through `key_to_chip8` to `set_key(k, true)`;
/// each key auto-releases after `KEY_HOLD_FRAMES` frames (stuck-key
/// guard; terminal auto-repeat keeps a held key held). Esc stays exit.
pub fn run(rom: &[u8]) {
    let saved = save_term_settings();
    enter_raw_mode();
    let (tx, rx) = mpsc::channel::<u8>();
    thread::spawn(move || {
        let mut lock = io::stdin().lock();
        let mut buf = [0u8; 64];
        loop {
            match lock.read(&mut buf) {
                Ok(0) | Err(_) => return,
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

    let mut machine = Machine::new(rom, Quirks::default());
    // Per-key hold counter: 0 = released, else frames since last press.
    // Terminal auto-repeat resets it, so a held key stays held; a tap
    // auto-releases after KEY_HOLD_FRAMES (stuck-key guard).
    let mut hold: [u32; 16] = [0; 16];
    let stdout = io::stdout();
    loop {
        for b in rx.try_iter() {
            if b == ESC {
                restore_term_settings(saved.as_deref());
                return;
            }
            if let Some(k) = key_to_chip8(b) {
                machine.set_key(k, true);
                hold[k as usize] = 1;
            }
        }
        for (k, age) in hold.iter_mut().enumerate() {
            if *age > 0 {
                *age += 1;
                if *age > KEY_HOLD_FRAMES {
                    machine.set_key(k as u8, false);
                    *age = 0;
                }
            }
        }
        machine.frame();
        let mut out = stdout.lock();
        // Clear + home so the screen redraws in place instead of scrolling
        // (WS9 defect fix; render() itself stays escape-free).
        if write!(out, "\x1b[2J\x1b[H{}", render(machine.screen())).is_err() {
            break;
        }
        thread::sleep(Duration::from_millis(16));
    }
    restore_term_settings(saved.as_deref());
}

/// Save the terminal settings with `stty -g` (stdin inherited, stdout
/// captured). Returns None when stdin is not a tty or stty is absent.
fn save_term_settings() -> Option<String> {
    let child = Command::new("stty")
        .arg("-g")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let out = child.wait_with_output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Make stdin non-blocking-per-character without full raw mode (output
/// post-processing stays on, so newlines keep working). Fails silently
/// when stdin is not a tty.
fn enter_raw_mode() {
    let _ = Command::new("stty")
        .args(["-icanon", "-echo", "min", "1", "time", "0"])
        .stderr(Stdio::null())
        .status();
}

/// Restore the settings saved by `save_term_settings`; a no-op when
/// nothing was saved (stdin was not a tty).
fn restore_term_settings(saved: Option<&str>) {
    if let Some(s) = saved {
        let _ = Command::new("stty").arg(s).stderr(Stdio::null()).status();
    }
}

#[cfg(test)]
mod tests {
    use super::key_to_chip8;

    #[test]
    fn qwerty_left_maps_to_vip_grid() {
        assert_eq!(key_to_chip8(b'1'), Some(1));
        assert_eq!(key_to_chip8(b'4'), Some(0xC));
        assert_eq!(key_to_chip8(b'a'), Some(7));
        assert_eq!(key_to_chip8(b'd'), Some(9));
        assert_eq!(key_to_chip8(b'v'), Some(0xF));
        assert_eq!(key_to_chip8(0x1B), None);
        assert_eq!(key_to_chip8(b'5'), None);
    }
}
