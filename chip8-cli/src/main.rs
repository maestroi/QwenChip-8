//! chip8-cli — CHIP-8 in your terminal. Thin wiring: parse argv, then run
//! --help, the headless runner, or the TUI.

use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = match chip8_cli::parse_args(&args) {
        Ok(mode) => mode,
        Err(msg) => {
            eprintln!("chip8-cli: {msg}");
            exit(1);
        }
    };
    match mode {
        chip8_cli::Mode::Help => print!("{}", chip8_cli::help_text()),
        chip8_cli::Mode::List => tui::run_list(&[]),
        chip8_cli::Mode::Play { rom, headless } => match headless {
            Some(h) => run_headless(&rom, &h),
            None => tui::run_game(&rom),
        },
    }
}

fn run_headless(rom_path: &std::path::Path, h: &chip8_cli::Headless) {
    let bytes = match std::fs::read(rom_path) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("chip8-cli: cannot read {}: {e}", rom_path.display());
            exit(1);
        }
    };
    let ppm = match chip8_cli::run_headless(&bytes, h) {
        Ok(ppm) => ppm,
        Err(msg) => {
            eprintln!("chip8-cli: {msg}");
            exit(1);
        }
    };
    if let Err(e) = std::fs::write(&h.screenshot, ppm) {
        eprintln!(
            "chip8-cli: cannot write screenshot {}: {e}",
            h.screenshot.display()
        );
        exit(1);
    }
}

// The TUI module is added by the skeleton's TUI step; until then the binary
// refuses interactive play with a one-line error instead of a panic.
mod tui {
    use std::process::exit;

    pub fn run_list(_roms: &[std::path::PathBuf]) -> ! {
        eprintln!("chip8-cli: terminal UI is not built yet");
        exit(1);
    }
    pub fn run_game(_rom: &std::path::Path) -> ! {
        eprintln!("chip8-cli: terminal UI is not built yet");
        exit(1);
    }
}
