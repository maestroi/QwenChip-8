//! Frontend rendering: headless PPM output and half-block text for the TUI.

use std::io;
use std::path::Path;

const WIDTH: usize = 64;
const HEIGHT: usize = 32;

/// Write `fb` as a binary P6 PPM: header "P6\n64 32\n255\n" (13 bytes) then
/// 64*32 RGB triples; on pixels white (255,255,255), off black.
pub fn write_ppm(p: &Path, fb: &[[bool; WIDTH]; HEIGHT]) -> io::Result<()> {
    let mut out: Vec<u8> = b"P6\n64 32\n255\n".to_vec();
    out.reserve(fb.len() * WIDTH * 3);
    for row in fb.iter() {
        for &px in row.iter() {
            let c = if px { 255 } else { 0 };
            out.extend_from_slice(&[c, c, c]);
        }
    }
    std::fs::write(p, out)
}

/// Render `fb` as 16 unicode half-block lines (each character covers two
/// screen rows): U+2588 both rows, U+2580 top only, U+2584 bottom only,
/// space for off.
pub fn half_block_lines(fb: &[[bool; WIDTH]; HEIGHT]) -> String {
    let mut s = String::new();
    for y in (0..HEIGHT).step_by(2) {
        for x in 0..WIDTH {
            let top = fb[y][x];
            let bottom = fb[y + 1][x];
            s.push(match (top, bottom) {
                (true, true) => '\u{2588}',
                (true, false) => '\u{2580}',
                (false, true) => '\u{2584}',
                (false, false) => ' ',
            });
        }
        s.push('\n');
    }
    s
}
