//! WS5 headless path: `--frames N --screenshot out.ppm ROM` writes a P3 PPM.
//! Structure is asserted exactly (magic, 64x32, 255 maxval, 2048 RGB triples);
//! pixel content is checked by scripts/evidence.sh against the upstream
//! reference, not here.

use std::process::Command;

const ROM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/1-chip8-logo.ch8");

#[test]
fn headless_writes_p3_ppm_screenshot() {
    let out = std::env::temp_dir().join("chip8-headless-skel.ppm");
    let _ = std::fs::remove_file(&out);
    let status = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "1", "--screenshot"])
        .arg(&out)
        .arg(ROM)
        .status()
        .expect("failed to run chip8-cli");
    assert!(status.success(), "chip8-cli exited with {status}");

    let data = std::fs::read(&out).expect("screenshot file was not written");
    let text = String::from_utf8_lossy(&data);
    let toks: Vec<&str> = text.split_whitespace().collect();
    assert_eq!(&toks[..4], ["P3", "64", "32", "255"], "bad PPM header");
    assert_eq!(toks.len(), 4 + 64 * 32 * 3, "expected 2048 RGB triples");
    for t in &toks[4..] {
        let v: u32 = t
            .parse()
            .unwrap_or_else(|_| panic!("non-numeric sample {t}"));
        assert!(v <= 255, "sample out of range: {v}");
    }
    let _ = std::fs::remove_file(&out);
}

#[test]
fn headless_frames_argument_is_respected() {
    // 10 frames must run without error and still produce a well-formed PPM.
    let out = std::env::temp_dir().join("chip8-headless-10f.ppm");
    let _ = std::fs::remove_file(&out);
    let status = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "10", "--screenshot"])
        .arg(&out)
        .arg(ROM)
        .status()
        .expect("failed to run chip8-cli");
    assert!(status.success(), "chip8-cli exited with {status}");
    let data = std::fs::read(&out).expect("screenshot file was not written");
    let text = String::from_utf8_lossy(&data);
    let toks: Vec<&str> = text.split_whitespace().collect();
    assert_eq!(&toks[..4], ["P3", "64", "32", "255"]);
    let _ = std::fs::remove_file(&out);
}
