//! B3a-1 doc-pin: the paddle-direction comment in `src/tui.rs` must carry the
//! MEASURED direction — headless runs on `roms/br8kout.ch8` (2026-12-10) show
//! key 7 moves the paddle LEFT (x 30→26→…→2→wrap) and key 9 RIGHT
//! (30→34→…→62→wrap) — not the `roms/LICENSES.md` "paddle: A and D" claim
//! (hex A/D do nothing in this ROM). Expected values are the measured marker
//! strings `7=left` / `9=right`, so this test FAILS on the old comment that
//! attributes the direction to LICENSES.md.
//!
//! B3a-2 behavioral test: map 'a'/'d' through `key_to_chip8` and tap the
//! mapped keys through the headless path on `roms/br8kout.ch8` (press frame
//! 100, release frame 110, run to 140 — the handoff's measured recipe,
//! re-measured 2026-12-10). Row 30 lit pixels must be exactly x=22-27 for
//! 'a' (LEFT) and x=38-43 for 'd' (RIGHT) vs baseline x=30-35. The expected
//! ranges are measured ground truth, so a swapped mapping fails here.

use std::path::Path;
use std::process::Command;

const ROM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/br8kout.ch8");

/// Lit x coordinates of row 30 in a P3 screenshot (RGB triples: toks[4:],
/// 3 vals/px; grayscale so the R channel is the luminance).
fn row30_lit_x(ppm: &Path) -> Vec<u32> {
    let text = std::fs::read_to_string(ppm).expect("read screenshot");
    let toks: Vec<&str> = text.split_whitespace().collect();
    assert_eq!(&toks[..4], ["P3", "64", "32", "255"], "bad PPM header");
    let vals: Vec<u32> = toks[4..]
        .iter()
        .step_by(3)
        .map(|t| {
            t.parse()
                .unwrap_or_else(|_| panic!("non-numeric sample {t}"))
        })
        .collect();
    (0..64)
        .filter(|x| vals[30 * 64 + x] > 127)
        .map(|x| x as u32)
        .collect()
}

fn tap(key_hex: char, out: &Path, dir: &Path) {
    let keys = dir.join(format!("k{key_hex}.txt"));
    std::fs::write(
        &keys,
        format!("100 {key_hex} press\n110 {key_hex} release\n"),
    )
    .expect("write keys file");
    let st = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "140", "--screenshot"])
        .arg(out)
        .args(["--input"])
        .arg(&keys)
        .arg(ROM)
        .status()
        .expect("failed to run chip8-cli");
    assert!(st.success(), "br8kout run exited {st}");
}

#[test]
fn paddle_moves_left_on_a_and_right_on_d() {
    use chip8_cli::tui::key_to_chip8;
    assert_eq!(key_to_chip8(b'a'), Some(7), "'a' must map to key 7");
    assert_eq!(key_to_chip8(b'd'), Some(9), "'d' must map to key 9");

    let dir = std::env::temp_dir().join("chip8-paddle-direction");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");

    let base = dir.join("base.ppm");
    let st = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .args(["--frames", "140", "--screenshot"])
        .arg(&base)
        .arg(ROM)
        .status()
        .expect("failed to run chip8-cli");
    assert!(st.success(), "baseline run exited {st}");
    assert_eq!(
        row30_lit_x(&base),
        (30..=35).map(|x| x as u32).collect::<Vec<u32>>(),
        "baseline paddle must sit at x=30-35"
    );

    let left = dir.join("a.ppm");
    tap('7', &left, &dir);
    assert_eq!(
        row30_lit_x(&left),
        (22..=27).map(|x| x as u32).collect::<Vec<u32>>(),
        "'a' (key 7) must move the paddle LEFT to x=22-27"
    );

    let right = dir.join("d.ppm");
    tap('9', &right, &dir);
    assert_eq!(
        row30_lit_x(&right),
        (38..=43).map(|x| x as u32).collect::<Vec<u32>>(),
        "'d' (key 9) must move the paddle RIGHT to x=38-43"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn tui_comment_pins_measured_paddle_direction() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tui.rs");
    let src = std::fs::read_to_string(&path).expect("read src/tui.rs");
    assert!(
        src.contains("7=left"),
        "tui.rs key_to_chip8 doc must state the measured direction 7=left (paddle); \
         none found — the old comment attributes it to roms/LICENSES.md"
    );
    assert!(
        src.contains("9=right"),
        "tui.rs key_to_chip8 doc must state the measured direction 9=right (paddle); \
         none found — the old comment attributes it to roms/LICENSES.md"
    );
}
