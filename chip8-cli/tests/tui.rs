//! Tests for the TUI's pure pieces: half-block rendering (GOAL.md: the
//! 64x32 screen is drawn as 64 columns x 16 half-block rows), the ROM list
//! discovery, and the status line (GOAL.md: the game's keys plus
//! `P pause  Esc back/quit`, beep marker while the sound timer is on).

use std::path::{Path, PathBuf};

use chip8_cli::tui::{half_block_rows, list_roms, status_line};
use chip8_cli::RomInfo;

fn info() -> RomInfo {
    RomInfo {
        title: "Br8kout".into(),
        howto: "Keys A and D slide the paddle.".into(),
        keys: "A D".into(),
        speed: 7,
    }
}

/// Two pixels stacked in one row: off/off -> space, top -> U+2580,
/// bottom -> U+2584, both -> U+2588 (the standard unicode block characters
/// the half-block rendering uses; GOAL.md: 64 columns x 16 rows).
#[test]
fn half_block_rows_encode_pixel_pairs() {
    let mut screen = [[false; 64]; 32];
    screen[0][0] = true; // top half only
    screen[1][0] = false;
    screen[0][1] = false; // bottom half only
    screen[1][1] = true;
    screen[0][2] = true; // full
    screen[1][2] = true;
    let rows = half_block_rows(&screen);
    assert_eq!(rows.len(), 16, "16 rows of half blocks");
    assert_eq!(rows[0].chars().count(), 64, "64 columns");
    let line: Vec<char> = rows[0].chars().collect();
    assert_eq!(line[0], '\u{2580}', "top pixel -> upper half block");
    assert_eq!(line[1], '\u{2584}', "bottom pixel -> lower half block");
    assert_eq!(line[2], '\u{2588}', "both pixels -> full block");
    assert_eq!(line[3], ' ', "no pixels -> space");
    // Everything else stays blank.
    assert!(rows[0].chars().skip(4).all(|c| c == ' '));
    assert_eq!(rows[1], " ".repeat(64), "row 1 (pixels 16,17) untouched");
}

/// The ROM list: every .ch8 in the directory, sorted; non-ROMs ignored.
#[test]
fn list_roms_finds_ch8_files_sorted() {
    let dir = PathBuf::from("/tmp/opencode/tui-test-roms");
    std::fs::create_dir_all(&dir).expect("make test dir");
    for name in ["b.ch8", "a.ch8", "notes.txt", "c.bin"] {
        std::fs::write(dir.join(name), b"\x00\x00").expect("write fixture");
    }
    let found = list_roms(&dir).expect("valid roms dir");
    let names: Vec<String> = found
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, vec!["a.ch8".to_string(), "b.ch8".to_string()]);
    // A missing directory is an error, not a panic.
    assert!(list_roms(Path::new("/tmp/opencode/definitely-not-here")).is_err());
}

/// GOAL.md: the status line shows the game's keys and `P pause  Esc back/quit`.
#[test]
fn status_line_shows_keys_and_controls() {
    let line = status_line(&info(), false);
    assert!(line.contains("A D"), "status shows the game's keys");
    assert!(
        line.contains("P pause  Esc back/quit"),
        "status shows the controls exactly as GOAL.md words them"
    );
    // Beep marker while the sound timer is on (GOAL.md: no audio output).
    let beep = status_line(&info(), true);
    assert_ne!(beep, line, "beep marker differs when the sound timer is on");
    assert!(
        beep.contains('\u{266a}') || beep.to_lowercase().contains("beep"),
        "beep marker present"
    );
    assert!(!line.contains('\u{266a}'), "no beep marker when silent");
}
