//! Headless frame mode (WS5/WS7): run N frames on a ROM and write a P3 PPM
//! screenshot of `Machine::screen()`. No terminal, no timing — deterministic.
//! Scripted input (WS7): `--input keys.txt` lines `<frame> <key> <press|release>`
//! are applied via `Machine::set_key` before frame `<frame>` runs (0-based;
//! frames at or past the end of the run are never applied).

use std::io::{self, Write};

use chip8_core::{Machine, Quirks};

/// One scripted keypad event: hold or release `key` before frame `frame`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub frame: u32,
    pub key: u8,
    pub pressed: bool,
}

/// Parse a keys file: one `<frame> <key> <press|release>` event per line.
/// Blank lines and `#` comments are skipped. `key` is a hex digit (0-F,
/// case-insensitive — the CHIP-8 keypad is hexadecimal). Errors name the
/// offending line.
pub fn parse_keys_file(path: &str) -> Result<Vec<KeyEvent>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("read {path}: {e}"))?;
    let mut events = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let bad = || format!("bad keys line {}: {line:?}", i + 1);
        let mut it = line.split_whitespace();
        let frame: u32 = it.next().and_then(|v| v.parse().ok()).ok_or_else(&bad)?;
        let key: u8 = it
            .next()
            .and_then(|k| u8::from_str_radix(k, 16).ok())
            .filter(|k| *k < 16)
            .ok_or_else(&bad)?;
        let pressed = match it.next() {
            Some("press") => true,
            Some("release") => false,
            _ => return Err(bad()),
        };
        if it.next().is_some() {
            return Err(bad());
        }
        events.push(KeyEvent {
            frame,
            key,
            pressed,
        });
    }
    Ok(events)
}

/// Run `frames` frames on `rom`, applying each `KeyEvent` via
/// `Machine::set_key` before its frame, and write a P3 PPM (64x32,
/// white-on-black) to `out`. Pixels are `255` on, `0` off.
pub fn write_screenshot<W: Write>(
    rom: &[u8],
    frames: u32,
    events: &[KeyEvent],
    out: &mut W,
) -> io::Result<()> {
    let mut machine = Machine::new(rom, Quirks::default());
    for frame in 0..frames {
        for e in events.iter().filter(|e| e.frame == frame) {
            machine.set_key(e.key, e.pressed);
        }
        machine.frame();
    }
    writeln!(out, "P3")?;
    writeln!(out, "64 32")?;
    writeln!(out, "255")?;
    for row in machine.screen() {
        for (x, on) in row.iter().enumerate() {
            if x > 0 {
                out.write_all(b" ")?;
            }
            let v = if *on { "255" } else { "0" };
            write!(out, "{v} {v} {v}")?;
        }
        out.write_all(b"\n")?;
    }
    out.flush()
}
