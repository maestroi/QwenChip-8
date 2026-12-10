//! chip8-cli — the emulator's binary crate (TUI + headless frame mode).
//!
//! No arguments: print the version. `--frames N --screenshot out.ppm ROM`:
//! run N frames headless (WS5) and write a P3 PPM of the final screen.
//! `--help` / `-h`: print usage and exit 0.
//! `--tui ROM`: render the screen as unicode half-block lines with raw
//! terminal mode via `stty`; Esc exits cleanly and restores the terminal.

use std::process::exit;

use chip8_cli::{headless, tui};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        println!("chip8-cli {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    let mut frames: Option<u32> = None;
    let mut screenshot: Option<String> = None;
    let mut input: Option<String> = None;
    let mut tui = false;
    let mut rom: Option<String> = None;
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                usage();
                return;
            }
            "--frames" => match it.next().and_then(|v| v.parse().ok()) {
                Some(n) => frames = Some(n),
                None => die("--frames needs a number"),
            },
            "--screenshot" => match it.next() {
                Some(p) => screenshot = Some(p),
                None => die("--screenshot needs a path"),
            },
            "--input" => match it.next() {
                Some(p) => input = Some(p),
                None => die("--input needs a path"),
            },
            "--tui" => tui = true,
            other => {
                if rom.is_none() {
                    rom = Some(other.to_string());
                } else {
                    die("unexpected extra argument");
                }
            }
        }
    }

    let rom = rom.unwrap_or_else(|| die("missing ROM path"));
    let rom_bytes = std::fs::read(&rom).unwrap_or_else(|e| die(&format!("read {rom}: {e}")));
    if tui {
        tui::run(&rom_bytes);
        return;
    }
    let frames = frames.unwrap_or_else(|| die("missing --frames N"));
    let screenshot = screenshot.unwrap_or_else(|| die("missing --screenshot out.ppm"));

    let events = match &input {
        Some(path) => headless::parse_keys_file(path).unwrap_or_else(|e| die(&e)),
        None => Vec::new(),
    };
    let file = std::fs::File::create(&screenshot)
        .unwrap_or_else(|e| die(&format!("create {screenshot}: {e}")));
    let mut writer = std::io::BufWriter::new(file);
    headless::write_screenshot(&rom_bytes, frames, &events, &mut writer)
        .unwrap_or_else(|e| die(&format!("write {screenshot}: {e}")));
}

fn usage() {
    println!(
        "chip8-cli {} — CHIP-8 emulator\n\
         \n\
         Usage:\n\
         \x20 chip8-cli --frames N --screenshot out.ppm [--input keys.txt] ROM\n\
         \x20 chip8-cli --tui ROM\n\
         \n\
         Options:\n\
         \x20 --frames N        run N frames headless and write a P3 PPM\n\
         \x20 --screenshot PATH write the final frame as a P3 PPM (required)\n\
         \x20 --input KEYS      scripted key input, lines `<frame> <key> <press|release>`\n\
         \x20 --tui             interactive terminal UI (Esc exits)\n\
         \x20 -h, --help        print this usage and exit",
        env!("CARGO_PKG_VERSION")
    );
}

fn die(msg: &str) -> ! {
    eprintln!("chip8-cli: {msg}");
    exit(1);
}
