//! chip8-cli: argument handling for the headless and TUI frontends.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use chip8_cli::input::{parse_key_script, run_headless};
use chip8_cli::tui::run_tui;
use chip8_core::quirks::Quirks;

const USAGE: &str = concat!(
    "usage: chip8-cli [--frames N] [--screenshot out.ppm] [--input keys.txt] ROM\n",
    "       chip8-cli --tui ROM\n",
    "\n",
    "  --frames N       number of frames to emulate headless (default 30)\n",
    "  --screenshot P   write the final framebuffer as a P6 PPM\n",
    "  --input keys.txt scripted key events: '<frame> <hex key> <press|release>'\n",
    "  --tui            interactive half-block TUI (Esc exits)\n",
);

fn die(msg: &str) -> ! {
    eprintln!("chip8-cli: {msg}");
    process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut frames: u32 = 30;
    let mut screenshot: Option<PathBuf> = None;
    let mut keys: Option<PathBuf> = None;
    let mut tui = false;
    let mut rom: Option<PathBuf> = None;

    let mut idx = 0;
    while idx < args.len() {
        let a = args[idx].as_str();
        idx += 1;
        match a {
            "--help" | "-h" => {
                print!("{USAGE}");
                return;
            }
            "--tui" => tui = true,
            "--frames" => {
                frames = match args.get(idx).and_then(|s| s.parse().ok()) {
                    Some(n) => n,
                    None => die("--frames needs a number"),
                };
                idx += 1;
            }
            "--screenshot" => {
                screenshot = Some(match args.get(idx) {
                    Some(v) => PathBuf::from(v),
                    None => die("--screenshot needs a path"),
                });
                idx += 1;
            }
            "--input" => {
                keys = Some(match args.get(idx) {
                    Some(v) => PathBuf::from(v),
                    None => die("--input needs a path"),
                });
                idx += 1;
            }
            other => {
                if rom.is_none() {
                    rom = Some(PathBuf::from(other));
                } else {
                    die(&format!("unexpected argument: {other}"));
                }
            }
        }
    }

    let rom_path = match rom {
        Some(r) => r,
        None => {
            eprint!("{USAGE}");
            process::exit(2);
        }
    };
    let rom_bytes = match fs::read(&rom_path) {
        Ok(b) => b,
        Err(e) => die(&format!("cannot read {}: {e}", rom_path.display())),
    };

    if tui {
        if let Err(e) = run_tui(&rom_bytes, Quirks::game_defaults()) {
            die(&format!("tui: {e}"));
        }
        return;
    }

    let script = match keys {
        Some(p) => match parse_key_script(&p) {
            Ok(s) => Some(s),
            Err(e) => die(&format!("bad key script: {e}")),
        },
        None => None,
    };
    let out = screenshot.unwrap_or_else(|| PathBuf::from("out.ppm"));
    if let Err(e) = run_headless(&rom_bytes, frames, script.as_ref(), &out) {
        die(&format!("headless: {e}"));
    }
    println!("wrote {} ({} frames)", out.display(), frames);
}
