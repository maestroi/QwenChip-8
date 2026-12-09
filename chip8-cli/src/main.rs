use std::process::exit;

const USAGE: &str = concat!(
    "usage: chip8-cli [--tui] [--input KEYS.txt] [--frames N --screenshot OUT.ppm] ROM.ch8\n",
    "headless: --frames N --screenshot writes a 64x32 P6 PPM; --tui plays in the terminal.\n",
);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprint!("{USAGE}");
        exit(2);
    }
    if args[0] == "-h" || args[0] == "--help" {
        print!("{USAGE}");
        exit(0);
    }
    // Emulation lands in increment 1.10; the scaffold only parses args and prints usage.
    eprintln!("chip8-cli: emulator not implemented yet (workspace scaffold)");
    eprint!("{USAGE}");
    exit(1);
}
