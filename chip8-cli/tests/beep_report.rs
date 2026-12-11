//! M3 ground truth: the headless runner must expose the CPU's beep flag in
//! its output. Reference: the Timendus suite README's beep test sets the
//! sound timer (Fx18) repeatedly, so `roms/7-beep.ch8` must report beeps,
//! while a ROM that never sets the sound timer (`roms/1-chip8-logo.ch8`)
//! must report none. Expected values are measured against the core's
//! documented behaviour, not from this program's own output.

use std::process::Command;

fn headless(rom: &str) -> String {
    let dir = std::env::temp_dir().join("chip8-beep-report-tests");
    std::fs::create_dir_all(&dir).unwrap();
    let ppm = dir.join(format!("{}.ppm", rom.replace(['/', '+'], "_")));
    let out = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "60", "--screenshot", ppm.to_str().unwrap(), rom])
        .output()
        .expect("run chip8-cli");
    assert!(out.status.success(), "chip8-cli failed on {rom}");
    let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    text
}

/// The number of frames the beep flag was observed in, parsed from the
/// headless report line `beep: sound timer set in N of M frames ...`.
/// Returns None when the run reports no beep at all.
fn beep_frames(text: &str) -> Option<u32> {
    let line = text.lines().find(|l| l.starts_with("beep:"))?;
    let after = line.split("in ").nth(1)?;
    let n: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
    n.parse().ok()
}

/// 7-beep drives Fx18 (sound timer) repeatedly: the headless run must report
/// a nonzero number of beep frames.
#[test]
fn beep_rom_reports_nonzero_beep_frames() {
    let text = headless("../roms/7-beep.ch8");
    let n = beep_frames(&text).unwrap_or_else(|| {
        panic!("7-beep headless output reports no beep flag; got:\n{text}");
    });
    assert!(n > 0, "7-beep must report beep frames, got {n}");
    assert!(n <= 60, "beep frames {n} exceed the 60-frame run");
}

/// A ROM that never sets the sound timer must report no beep: this is what
/// makes the beep leg discriminative (a always-printing report would pass
/// even on a core that ignores Fx18).
#[test]
fn silent_rom_reports_no_beep() {
    let text = headless("../roms/1-chip8-logo.ch8");
    assert!(
        beep_frames(&text).is_none(),
        "1-chip8-logo never sets the sound timer, but the run reported:\n{text}"
    );
}
