//! chip8-cli — frontend library: argument parsing, keys-file parsing, ROM
//! metadata, PPM writer, headless runner and TUI. The binary `chip8-cli`
//! (src/main.rs) wires these together.

use std::path::Path;

/// One line of a `--keys` file: on which frame, which keyboard key, pressed
/// or released.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyInput {
    pub frame: u32,
    pub key: char,
    pub pressed: bool,
}

/// Parse a keys file's text. Stub: always returns no events.
pub fn parse_keys(_text: &str) -> Result<Vec<KeyInput>, String> {
    Ok(Vec::new())
}

/// What the frontend knows about a ROM: title, one-line how-to, the keys the
/// game uses (for the status line), and instructions per frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RomInfo {
    pub title: &'static str,
    pub howto: &'static str,
    pub keys: &'static str,
    pub speed: u32,
}

/// Metadata for a ROM by file name. Stub: generic entry for everything.
pub fn rom_info(_name: &str) -> RomInfo {
    RomInfo {
        title: "ROM",
        howto: "no help available",
        keys: "1 2 3 4 Q W E R A S D F Z X C V",
        speed: 15,
    }
}

/// Instructions per frame for a ROM (default 15; br8kout 7, danm8ku 1000).
pub fn speed_for(_name: &str) -> u32 {
    15
}

/// Map a keyboard key to a hex keypad key (COSMAC VIP map). Stub: no mapping.
pub fn hex_key(_c: char) -> Option<u8> {
    None
}

/// Render the framebuffer as Netpbm P6 bytes (64x32, one byte per pixel).
/// Stub: header only, no pixels.
pub fn ppm_bytes(_screen: &[[bool; 64]; 32]) -> Vec<u8> {
    b"P6\n64 32\n255\n".to_vec()
}

/// Write the framebuffer to `path` as a Netpbm P6 PPM.
pub fn write_ppm(screen: &[[bool; 64]; 32], path: &Path) -> std::io::Result<()> {
    std::fs::write(path, ppm_bytes(screen))
}
