//! chip8-cli — frontend library: argument parsing, keys-file parsing, ROM
//! metadata, PPM writer, the headless runner and the TUI (`tui` module).
//! The binary `chip8-cli` (src/main.rs) wires these together.

pub mod tui;

use std::path::{Path, PathBuf};

use chip8_core::Chip8;

/// One line of a `--keys` file: on which frame, which keyboard key, pressed
/// or released.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyInput {
    pub frame: u32,
    pub key: char,
    pub pressed: bool,
}

/// The one COSMAC VIP keypad map (GOAL.md, everywhere):
/// keyboard `1 2 3 4 / Q W E R / A S D F / Z X C V`
/// = hex `1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F`, lower and upper case.
const KEYMAP: [(char, u8); 16] = [
    ('1', 1),
    ('2', 2),
    ('3', 3),
    ('4', 0xC),
    ('q', 4),
    ('w', 5),
    ('e', 6),
    ('r', 0xD),
    ('a', 7),
    ('s', 8),
    ('d', 9),
    ('f', 0xE),
    ('z', 0xA),
    ('x', 0),
    ('c', 0xB),
    ('v', 0xF),
];

/// Map a keyboard key to its hex keypad key, case-insensitively.
pub fn hex_key(c: char) -> Option<u8> {
    let lower = c.to_ascii_lowercase();
    KEYMAP
        .iter()
        .find(|(k, _)| *k == lower)
        .map(|(_, hex)| *hex)
}

/// Instructions per frame per ROM (GOAL.md); everything else is 15.
pub fn speed_for(name: &str) -> u32 {
    match name {
        "br8kout.ch8" => 7,
        "danm8ku.ch8" => 1000,
        _ => 15,
    }
}

/// What the frontend knows about a ROM: title, one-line how-to, the keys the
/// game uses (for the status line), and instructions per frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RomInfo {
    pub title: String,
    pub howto: String,
    pub keys: String,
    pub speed: u32,
}

const ALL_KEYS: &str = "1 2 3 4 Q W E R A S D F Z X C V";

/// Metadata for a ROM by file name; unknown files get a generic entry.
pub fn rom_info(name: &str) -> RomInfo {
    let speed = speed_for(name);
    match name {
        "br8kout.ch8" => RomInfo {
            title: "Br8kout".into(),
            howto: "Keys A and D slide the paddle; clear the bricks without letting the ball past you.".into(),
            keys: "A D".into(),
            speed,
        },
        "danm8ku.ch8" => RomInfo {
            title: "Danm8ku".into(),
            howto: "Survive 8 waves of bullet patterns: W A S D move; press a key to start and after a hit.".into(),
            keys: "W A S D".into(),
            speed,
        },
        "1-chip8-logo.ch8" => RomInfo {
            title: "Chip-8 Logo".into(),
            howto: "Test ROM: draws the CHIP-8 logo.".into(),
            keys: ALL_KEYS.into(),
            speed,
        },
        "2-ibm-logo.ch8" => RomInfo {
            title: "IBM Logo".into(),
            howto: "Test ROM: draws the IBM logo.".into(),
            keys: ALL_KEYS.into(),
            speed,
        },
        "3-corax+.ch8" => RomInfo {
            title: "Corax+".into(),
            howto: "Test ROM: instruction correctness, ends on checkmarks.".into(),
            keys: ALL_KEYS.into(),
            speed,
        },
        "4-flags.ch8" => RomInfo {
            title: "Flags".into(),
            howto: "Test ROM: instruction flags, ends on checkmarks.".into(),
            keys: ALL_KEYS.into(),
            speed,
        },
        "5-quirks.ch8" => RomInfo {
            title: "Quirks".into(),
            howto: "Test ROM: quirk detection (not passed with quirks off).".into(),
            keys: ALL_KEYS.into(),
            speed,
        },
        "6-keypad.ch8" => RomInfo {
            title: "Keypad".into(),
            howto: "Test ROM: press each of the 16 keys to see it light.".into(),
            keys: ALL_KEYS.into(),
            speed,
        },
        "7-beep.ch8" => RomInfo {
            title: "Beep".into(),
            howto: "Test ROM: sound timer beeps (shown as a beep marker).".into(),
            keys: ALL_KEYS.into(),
            speed,
        },
        _ => {
            let stem = name
                .rsplit_once('/')
                .map_or(name, |(_, file)| file)
                .strip_suffix(".ch8")
                .unwrap_or(name);
            RomInfo {
                title: stem.into(),
                howto: "CHIP-8 ROM — no help available.".into(),
                keys: ALL_KEYS.into(),
                speed,
            }
        }
    }
}

/// Parse a keys file's text: `<frame> <keyboard key> <press|release>` per
/// line; `#` comments and blank lines are ignored. Errors are one-liners.
pub fn parse_keys(text: &str) -> Result<Vec<KeyInput>, String> {
    let mut out = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let at = format!("keys line {}", i + 1);
        let mut fields = line.split_whitespace();
        let frame: u32 = fields
            .next()
            .ok_or_else(|| format!("{at}: missing frame number"))?
            .parse()
            .map_err(|_| format!("{at}: frame number is not a number"))?;
        let key: char = fields
            .next()
            .ok_or_else(|| format!("{at}: missing key"))?
            .chars()
            .next()
            .ok_or_else(|| format!("{at}: missing key"))?;
        let state = fields
            .next()
            .ok_or_else(|| format!("{at}: missing press/release"))?;
        if fields.next().is_some() {
            return Err(format!("{at}: too many fields"));
        }
        let pressed = match state {
            "press" => true,
            "release" => false,
            _ => return Err(format!("{at}: state must be 'press' or 'release'")),
        };
        if hex_key(key).is_none() {
            return Err(format!(
                "{at}: '{key}' is not a game key (see the keypad map in --help)"
            ));
        }
        out.push(KeyInput {
            frame,
            key,
            pressed,
        });
    }
    Ok(out)
}

/// Render the framebuffer as Netpbm P6 bytes: header `P6\n64 32\n255\n`,
/// then one RGB triplet per pixel (lit = FF FF FF, off = 00 00 00), row by
/// row — the real P6 binary format (3 bytes/pixel, 6157 bytes total), which
/// standard readers (`identify`, PIL) open. (T2: the old writer emitted one
/// byte per pixel under the P6 header — 2061 bytes — which no reader accepts.)
pub fn ppm_bytes(screen: &[[bool; 64]; 32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(13 + 64 * 32 * 3);
    out.extend_from_slice(b"P6\n64 32\n255\n");
    for row in screen {
        for &px in row.iter() {
            let v = u8::from(px) * 0xFF;
            out.extend_from_slice(&[v, v, v]);
        }
    }
    out
}

/// Write the framebuffer to `path` as a Netpbm P6 PPM.
pub fn write_ppm(screen: &[[bool; 64]; 32], path: &Path) -> std::io::Result<()> {
    std::fs::write(path, ppm_bytes(screen))
}

/// A headless run: frame count, screenshot path, key script, per-frame speed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Headless {
    pub frames: u32,
    pub screenshot: PathBuf,
    pub keys: Vec<KeyInput>,
    /// Instructions per frame (per-ROM default; `--speed N` overrides).
    pub speed: u32,
}

/// What the binary should do, parsed from argv (without the program name).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    /// Print --help (carries the keypad map).
    Help,
    /// Full-screen ROM list (TUI).
    List,
    /// Play a ROM: TUI, or headless when requested.
    Play {
        rom: PathBuf,
        headless: Option<Headless>,
    },
}

/// Parse argv. Errors are one-liners (the binary turns them into exit 1).
pub fn parse_args(args: &[String]) -> Result<Mode, String> {
    let mut help = false;
    let mut headless = false;
    let mut frames: Option<u32> = None;
    let mut screenshot: Option<PathBuf> = None;
    let mut keys_path: Option<PathBuf> = None;
    let mut speed: Option<u32> = None;
    let mut rom: Option<PathBuf> = None;

    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--help" | "-h" => help = true,
            "--headless" => headless = true,
            "--frames" => frames = Some(next_num(&mut it, "--frames")?),
            "--screenshot" => screenshot = Some(next_path(&mut it, "--screenshot")?),
            "--speed" => speed = Some(next_num(&mut it, "--speed")?),
            "--keys" => keys_path = Some(next_path(&mut it, "--keys")?),
            other => {
                if other.starts_with('-') {
                    return Err(format!("unknown option '{other}' (see --help)"));
                }
                if rom.is_some() {
                    return Err("only one ROM path may be given".into());
                }
                rom = Some(PathBuf::from(other));
            }
        }
    }

    if help {
        return Ok(Mode::Help);
    }
    if !headless {
        // TUI: list when no ROM given, play otherwise. (TUI itself lives in
        // src/tui.rs; the binary wires it.)
        return Ok(match rom {
            Some(rom) => Mode::Play {
                rom,
                headless: None,
            },
            None => Mode::List,
        });
    }

    let frames = frames.ok_or("--headless needs --frames N")?;
    let screenshot = screenshot.ok_or("--headless needs --screenshot out.ppm")?;
    let rom = rom.ok_or("--headless needs a ROM path")?;
    let keys = match keys_path {
        Some(path) => {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("cannot read keys file {}: {e}", path.display()))?;
            parse_keys(&text)?
        }
        None => Vec::new(),
    };
    let name = rom
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let speed = speed.unwrap_or_else(|| speed_for(&name));
    Ok(Mode::Play {
        rom,
        headless: Some(Headless {
            frames,
            screenshot,
            keys,
            speed,
        }),
    })
}

fn next_num(it: &mut std::slice::Iter<'_, String>, flag: &str) -> Result<u32, String> {
    let value = it
        .next()
        .ok_or_else(|| format!("{flag} needs a value"))?
        .clone();
    value
        .parse()
        .map_err(|_| format!("{flag}: '{value}' is not a number"))
}

fn next_path(it: &mut std::slice::Iter<'_, String>, flag: &str) -> Result<PathBuf, String> {
    let value = it
        .next()
        .ok_or_else(|| format!("{flag} needs a value"))?
        .clone();
    Ok(PathBuf::from(value))
}

/// Run `rom` headless: `frames` frames of `speed` instructions each, key
/// events applied before the frame they name, timers ticked once per frame
/// (60 Hz). Returns the final screenshot as PPM bytes.
pub fn run_headless(rom: &[u8], h: &Headless) -> Result<Vec<u8>, String> {
    let mut chip = Chip8::new(rom).map_err(|e| e.to_string())?;
    for frame in 1..=h.frames {
        for k in &h.keys {
            if k.frame == frame {
                if let Some(hex) = hex_key(k.key) {
                    chip.set_key(hex, k.pressed);
                }
            }
        }
        for _ in 0..h.speed {
            chip.step().map_err(|e| format!("frame {frame}: {e}"))?;
        }
        chip.tick();
    }
    Ok(ppm_bytes(chip.screen()))
}

/// The --help text; carries the keypad map (GOAL convention: everywhere).
pub fn help_text() -> String {
    "chip8-cli — CHIP-8 in your terminal\n\
     \n\
     Usage:\n\
     \x20 chip8-cli                          full-screen ROM list\n\
     \x20 chip8-cli ROM.ch8                  play a ROM\n\
     \x20 chip8-cli --headless --frames N --screenshot out.ppm \n\
     \x20        [--keys keys.txt] [--speed N] ROM.ch8\n\
     \n\
     keys.txt lines: <frame> <keyboard key> <press|release>, e.g. '10 a press'.\n\
     \n\
     Keypad (COSMAC VIP map, lower and upper case):\n\
     \x20 1 2 3 4   ->  1 2 3 C\n\
     \x20 Q W E R   ->  4 5 6 D\n\
     \x20 A S D F   ->  7 8 9 E\n\
     \x20 Z X C V   ->  A 0 B F\n\
     \n\
     Speed (instructions per frame): br8kout 7, danm8ku 1000, others 15;\n\
     --speed N overrides. Timers tick at 60 Hz.\n"
        .to_string()
}
