//! Skeleton ground-truth tests for chip8-cli: exact PPM bytes (documented
//! P6 format), exact half-block glyphs (unicode U+2580/2584/2588), exact
//! key-script parse results, and drawn pixels in a headless screenshot.
//! Expected values come from the documented formats, not own output.

use chip8_cli::input::{parse_key_script, run_headless};
use chip8_cli::render::{half_block_lines, write_ppm};

fn tmpdir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join("chip8-skeleton-tests").join(name);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// P6 binary PPM: header "P6\n64 32\n255\n" (13 bytes) then 64*32 RGB triples.
/// Set pixel = white (255,255,255), unset = black. Exact byte comparison.
#[test]
fn write_ppm_emits_exact_p6_bytes() {
    let mut fb = [[false; 64]; 32];
    fb[0][0] = true;
    fb[31][63] = true;
    let dir = tmpdir("ppm");
    let p = dir.join("frame.ppm");
    write_ppm(&p, &fb).unwrap();
    let bytes = std::fs::read(&p).unwrap();
    let mut expect: Vec<u8> = b"P6\n64 32\n255\n".to_vec();
    for row in fb.iter() {
        for &px in row.iter() {
            let c = if px { 255 } else { 0 };
            expect.extend_from_slice(&[c, c, c]);
        }
    }
    assert_eq!(bytes.len(), 6157, "13-byte header + 64*32*3 pixel bytes");
    assert_eq!(bytes, expect);
}

/// TUI render uses unicode half blocks: 32 screen rows -> 16 character rows.
/// U+2580 top half, U+2584 bottom half, U+2588 full block, space = off.
#[test]
fn half_block_lines_uses_documented_glyphs() {
    let mut fb = [[false; 64]; 32];
    fb[0][0] = true; // top only    -> upper half block
    fb[1][1] = true; // bottom only -> lower half block
    fb[0][2] = true;
    fb[1][2] = true; // both        -> full block
    let lines = half_block_lines(&fb);
    let l0: Vec<char> = lines.lines().next().unwrap().chars().collect();
    assert_eq!(l0[0], '\u{2580}', "top pixel only -> U+2580");
    assert_eq!(l0[1], '\u{2584}', "bottom pixel only -> U+2584");
    assert_eq!(l0[2], '\u{2588}', "both pixels -> U+2588");
    assert_eq!(l0[3], ' ', "no pixels -> space");
    assert_eq!(lines.lines().count(), 16, "32 screen rows -> 16 char rows");
}

/// keys.txt format fixed here: one event per line "<frame> <hex key>
/// <press|release>", '#' comments and blank lines ignored.
#[test]
fn parse_key_script_reads_exact_events() {
    let dir = tmpdir("keys");
    let p = dir.join("keys.txt");
    std::fs::write(&p, "3 4 press\n# comment\n\n5 d release\n").unwrap();
    let ks = parse_key_script(&p).unwrap();
    let expected = [(3u32, 4u8, true), (5, 0xd, false)];
    assert_eq!(ks.events(), expected);
}

/// Garbage input must be rejected, not silently ignored.
#[test]
fn parse_key_script_rejects_garbage() {
    let dir = tmpdir("keys-bad");
    let p = dir.join("keys.txt");
    std::fs::write(&p, "this is not a script\n").unwrap();
    assert!(parse_key_script(&p).is_err());
}

/// End to end inside the CLI: synthetic ROM draws a known sprite; the
/// screenshot PPM must contain exactly those pixels (exact byte values).
#[test]
fn run_headless_renders_drawn_pixels_to_ppm() {
    // 0x200: 60 02   V0 = 2 (x)
    // 0x202: 61 03   V1 = 3 (y)
    // 0x204: A2 0A   I  = 0x20A
    // 0x206: D0 12   draw 1 row (0xFF) at (2,3)
    // 0x208: 10 08   jump to self (endless loop)
    // 0x20A: FF      sprite row
    let rom = [
        0x60, 0x02, 0x61, 0x03, 0xA2, 0x0A, 0xD0, 0x12, 0x10, 0x08, 0xFF,
    ];
    let dir = tmpdir("headless");
    let p = dir.join("frame.ppm");
    run_headless(&rom, 2, None, &p).unwrap();
    let bytes = std::fs::read(&p).unwrap();
    let px = |x: usize, y: usize| {
        let o = 13 + (y * 64 + x) * 3;
        (bytes[o], bytes[o + 1], bytes[o + 2])
    };
    assert_eq!(px(2, 3), (255, 255, 255), "sprite pixel (2,3) on");
    assert_eq!(px(9, 3), (255, 255, 255), "sprite spans x=2..9");
    assert_eq!(px(2, 10), (0, 0, 0), "pixel (2,10) untouched");
}
