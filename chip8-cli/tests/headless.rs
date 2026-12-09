// Increment 1.6a headless contract: `--frames N --screenshot OUT.ppm ROM.ch8`
// exits 0 and writes a 64x32 P6 PPM with the exact 13-byte header
// "P6\n64 32\n255\n" (LESSONS.md / scripts/check-milestones.sh nonblank).
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(args)
        .output()
        .expect("failed to execute chip8-cli")
}

#[test]
fn headless_run_writes_valid_ppm() {
    let dir = std::env::temp_dir();
    let rom = dir.join("chip8-1.6a-headless.ch8");
    let ppm = dir.join("chip8-1.6a-out.ppm");
    // Tiny ROM: just CLS (00E0); draw lands in 1.8 so the frame stays black.
    std::fs::write(&rom, [0x00, 0xE0]).expect("write test rom");
    let out = run(&[
        "--frames",
        "1",
        "--screenshot",
        ppm.to_str().unwrap(),
        rom.to_str().unwrap(),
    ]);
    assert!(
        out.status.success(),
        "headless run must exit 0, got {:?}",
        out.status.code()
    );
    let bytes = std::fs::read(&ppm).expect("read screenshot");
    assert_eq!(
        &bytes[..13],
        b"P6\n64 32\n255\n",
        "exact header per check-milestones.sh"
    );
    assert_eq!(
        bytes.len(),
        13 + 64 * 32 * 3,
        "header + 6144 RGB pixel bytes per check-milestones.sh"
    );
    assert!(
        bytes[13..].iter().all(|&b| b == 0),
        "CLS-only rom stays black until draw (1.8) lands"
    );
    let _ = std::fs::remove_file(&rom);
    let _ = std::fs::remove_file(&ppm);
}

#[test]
fn missing_rom_fails() {
    let out = run(&[
        "--frames",
        "1",
        "--screenshot",
        "/tmp/chip8-1.6a-nope.ppm",
        "/nonexistentrom.ch8",
    ]);
    assert!(
        !out.status.success(),
        "missing rom must exit nonzero, got 0"
    );
}
