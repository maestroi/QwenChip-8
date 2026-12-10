//! chip8-cli — the only crate that does I/O (ARCHITECTURE.md).
//!
//! Headless mode (PLAN.md Phase 0a): `chip8-cli [--frames N] [--screenshot
//! OUT.ppm] ROM` runs the ROM through the core and writes the final
//! framebuffer as a P6 PPM. `--input`/`--tui` arrive with later increments.

use std::process::ExitCode;

const USAGE: &str = "usage: chip8-cli [--frames N] [--screenshot OUT.ppm] <rom.ch8>";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("{msg}");
            eprintln!("{USAGE}");
            ExitCode::FAILURE
        }
    }
}

/// Parse argv, read the ROM, run the headless frame loop, write the PPM.
fn run() -> Result<(), String> {
    let mut frames: u32 = chip8_cli::headless::DEFAULT_FRAMES;
    let mut screenshot: Option<String> = None;
    let mut rom_path: Option<String> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--frames" => {
                frames = args
                    .next()
                    .ok_or_else(|| "--frames needs a number".to_string())?
                    .parse()
                    .map_err(|_| "--frames needs a positive integer".to_string())?;
            }
            "--screenshot" => {
                screenshot = Some(
                    args.next()
                        .ok_or_else(|| "--screenshot needs a path".to_string())?,
                );
            }
            other => {
                if rom_path.is_some() {
                    return Err(format!("unexpected argument: {other}"));
                }
                rom_path = Some(other.to_string());
            }
        }
    }

    let rom_path = rom_path.ok_or_else(|| "no ROM given".to_string())?;
    let rom = std::fs::read(&rom_path).map_err(|e| format!("cannot read ROM {rom_path}: {e}"))?;

    let ppm = chip8_cli::headless::run_headless(&rom, frames)
        .map_err(|e| format!("cannot run ROM {rom_path}: {e:?}"))?;

    if let Some(path) = &screenshot {
        std::fs::write(path, &ppm).map_err(|e| format!("cannot write screenshot {path}: {e}"))?;
    }

    println!(
        "ran {frames} frames of {rom_path} ({} bytes); {}",
        rom.len(),
        match &screenshot {
            Some(path) => format!("screenshot written to {path}"),
            None => "no --screenshot given".to_string(),
        }
    );
    Ok(())
}
