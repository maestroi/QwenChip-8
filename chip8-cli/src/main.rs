//! chip8-cli — the emulator's binary crate (TUI + headless frame mode).
//!
//! No arguments: print the version. `--frames N --screenshot out.ppm ROM`:
//! run N frames headless (WS5) and write a P3 PPM of the final screen.
//! The TUI (WS6) lands in a later increment.

use std::process::exit;

mod headless;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        println!("chip8-cli {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    let mut frames: Option<u32> = None;
    let mut screenshot: Option<String> = None;
    let mut rom: Option<String> = None;
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--frames" => match it.next().and_then(|v| v.parse().ok()) {
                Some(n) => frames = Some(n),
                None => die("--frames needs a number"),
            },
            "--screenshot" => match it.next() {
                Some(p) => screenshot = Some(p),
                None => die("--screenshot needs a path"),
            },
            other => {
                if rom.is_none() {
                    rom = Some(other.to_string());
                } else {
                    die("unexpected extra argument");
                }
            }
        }
    }

    let frames = frames.unwrap_or_else(|| die("missing --frames N"));
    let screenshot = screenshot.unwrap_or_else(|| die("missing --screenshot out.ppm"));
    let rom = rom.unwrap_or_else(|| die("missing ROM path"));

    let rom_bytes = std::fs::read(&rom).unwrap_or_else(|e| die(&format!("read {rom}: {e}")));
    let file = std::fs::File::create(&screenshot)
        .unwrap_or_else(|e| die(&format!("create {screenshot}: {e}")));
    let mut writer = std::io::BufWriter::new(file);
    headless::write_screenshot(&rom_bytes, frames, &mut writer)
        .unwrap_or_else(|e| die(&format!("write {screenshot}: {e}")));
}

fn die(msg: &str) -> ! {
    eprintln!("chip8-cli: {msg}");
    exit(1);
}
