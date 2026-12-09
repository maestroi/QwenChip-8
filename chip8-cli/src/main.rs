use std::process::exit;

const USAGE: &str = concat!(
    "usage: chip8-cli [--tui] [--input KEYS.txt] [--frames N --screenshot OUT.ppm] ROM.ch8\n",
    "headless: --frames N --screenshot writes a 64x32 P6 PPM; --tui plays in the terminal.\n",
);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => exit(0),
        Err(msg) => {
            eprintln!("chip8-cli: {msg}");
            eprint!("{USAGE}");
            exit(1);
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    if args.is_empty() {
        eprint!("{USAGE}");
        exit(2);
    }
    if args[0] == "-h" || args[0] == "--help" {
        print!("{USAGE}");
        exit(0);
    }
    let mut frames: Option<usize> = None;
    let mut screenshot: Option<String> = None;
    let mut input: Option<String> = None;
    let mut rom: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--frames" => {
                i += 1;
                let v = args.get(i).ok_or("--frames needs a frame count")?;
                frames = Some(
                    v.parse()
                        .map_err(|_| format!("--frames: not a number: {v}"))?,
                );
            }
            "--screenshot" => {
                i += 1;
                screenshot = Some(
                    args.get(i)
                        .ok_or("--screenshot needs an output path")?
                        .clone(),
                );
            }
            "--tui" => return Err("--tui is not implemented yet (lands in increment 5.1b)".into()),
            "--input" => {
                i += 1;
                input = Some(args.get(i).ok_or("--input needs a script path")?.clone());
            }
            other => rom = Some(other.to_string()),
        }
        i += 1;
    }
    let frames = frames.ok_or("--frames N is required")?;
    let screenshot = screenshot.ok_or("--screenshot OUT.ppm is required")?;
    let rom = rom.ok_or("ROM path is required")?;
    let bytes = std::fs::read(&rom).map_err(|e| format!("cannot read {rom}: {e}"))?;
    let mut emu = chip8_core::Emulator::new();
    emu.load_rom(&bytes)
        .map_err(|e| format!("cannot load {rom}: {e}"))?;
    // 3.1b: scripted input — events with frame == f apply before frame f runs.
    let script = match &input {
        Some(path) => {
            let text =
                std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
            chip8_core::parse_key_script(&text).map_err(|e| format!("invalid input {path}: {e}"))?
        }
        None => Vec::new(),
    };
    for f in 0..frames {
        for e in &script {
            if e.frame == f as u64 {
                emu.keys[e.key as usize] = e.press;
            }
        }
        emu.run_frame();
    }
    // P6 PPM, 64x32 RGB, bright on black; check-milestones.sh nonblank requires
    // the exact 13-byte header "P6\n64 32\n255\n" + 6144 pixel bytes (3 per pixel).
    let mut ppm = Vec::with_capacity(13 + 64 * 32 * 3);
    ppm.extend_from_slice(b"P6\n64 32\n255\n");
    for &on in &emu.display {
        let v = if on { 255 } else { 0 };
        ppm.extend_from_slice(&[v, v, v]);
    }
    std::fs::write(&screenshot, &ppm).map_err(|e| format!("cannot write {screenshot}: {e}"))?;
    Ok(())
}
