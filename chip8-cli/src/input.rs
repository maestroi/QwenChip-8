//! Scripted input (keys.txt) and the headless runner.
//!
//! keys.txt format (fixed here): one event per line
//!   `<frame> <hex key 0-F> <press|release>`
//! Blank lines and `#` comments are ignored. Events with frame number N are
//! applied before frame N is emulated.

use std::fs;
use std::io;
use std::path::Path;

use chip8_core::cpu::Cpu;
use chip8_core::quirks::Quirks;

#[derive(Clone, Debug)]
pub struct KeyScript {
    events: Vec<(u32, u8, bool)>,
}

impl KeyScript {
    pub fn events(&self) -> &[(u32, u8, bool)] {
        &self.events
    }
}

pub fn parse_key_script(p: &Path) -> io::Result<KeyScript> {
    let text = fs::read_to_string(p)?;
    let mut events = Vec::new();
    for (ln, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let bad = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "{}:{}: bad key script line: {:?}",
                    p.display(),
                    ln + 1,
                    line
                ),
            )
        };
        let mut parts = line.split_whitespace();
        let frame: u32 = match parts.next().and_then(|t| t.parse().ok()) {
            Some(f) => f,
            None => return Err(bad()),
        };
        let key: u8 = match parts.next().and_then(|t| u8::from_str_radix(t, 16).ok()) {
            Some(k) if k < 16 => k,
            _ => return Err(bad()),
        };
        let pressed = match parts.next() {
            Some("press") => true,
            Some("release") => false,
            _ => return Err(bad()),
        };
        if parts.next().is_some() {
            return Err(bad());
        }
        events.push((frame, key, pressed));
    }
    Ok(KeyScript { events })
}

/// Run `frames` frames (~60 Hz) applying scripted key events, then write the
/// final framebuffer as a PPM screenshot.
pub fn run_headless(rom: &[u8], frames: u32, s: Option<&KeyScript>, ppm: &Path) -> io::Result<()> {
    let mut cpu = Cpu::new(rom, Quirks::game_defaults());
    let mut beep_frames = 0u32;
    let mut peak_sound = 0u8;
    for frame in 0..frames {
        if let Some(script) = s {
            for &(f, key, pressed) in script.events() {
                if f == frame {
                    cpu.set_key(key, pressed);
                }
            }
        }
        cpu.tick(16);
        if cpu.beep() {
            beep_frames += 1;
        }
        peak_sound = peak_sound.max(cpu.sound_timer());
    }
    // M3: the beep flag must be observable in headless output (sound is a
    // tracked flag only — GOAL.md makes audio output a non-goal). Reported
    // only when the ROM actually set the sound timer, so a run that reports
    // nothing proves the ROM never beeped (discriminative, per ACCEPTANCE M3).
    if beep_frames > 0 {
        println!(
            "beep: sound timer set in {} of {} frames (peak {})",
            beep_frames, frames, peak_sound
        );
    }
    crate::render::write_ppm(ppm, &cpu.framebuffer())
}
