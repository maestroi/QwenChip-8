//! T2 (urgent, human ticket): `--screenshot` must write a REAL Netpbm P6 PPM.
//!
//! Ground truth: the Netpbm P6 spec — a `P6` binary PPM with maxval 255 stores
//! one RGB TRIPLET (3 bytes) per pixel, so a 64x32 image is exactly
//! 13-byte header + 64*32*3 = 6157 bytes. The old writer emitted 1 byte per
//! pixel (2061 bytes total) under a P6 header, which real readers reject
//! (`identify`: "unable to read image data"). These tests pin the spec values.

use chip8_cli::ppm_bytes;

/// Header must be exactly `P6\n64 32\n255\n`.
#[test]
fn header_is_p6_64x32_255() {
    let screen = [[false; 64]; 32];
    let bytes = ppm_bytes(&screen);
    assert_eq!(&bytes[..13], b"P6\n64 32\n255\n", "P6 header");
}

/// A 64x32 P6 file carries 3 bytes per pixel: 13 + 6144 = 6157 total.
#[test]
fn size_is_header_plus_rgb_triplets() {
    let screen = [[false; 64]; 32];
    let bytes = ppm_bytes(&screen);
    assert_eq!(
        bytes.len(),
        13 + 64 * 32 * 3,
        "P6 stores RGB triplets: 64*32*3 bytes of pixel data"
    );
}

/// Lit pixel -> white triplet (FF FF FF), unlit -> black (00 00 00),
/// row by row, left to right (P6 is row-major RGB).
#[test]
fn pixels_are_rgb_triplets() {
    let mut screen = [[false; 64]; 32];
    screen[0][0] = true; // first pixel of the first row: white
    screen[31][63] = true; // last pixel of the last row: white
    let bytes = ppm_bytes(&screen);
    let data = &bytes[13..];
    // (0,0) lit -> bytes 0..3 are FF FF FF
    assert_eq!(
        &data[0..3],
        &[0xFF, 0xFF, 0xFF],
        "lit pixel (0,0) is white RGB"
    );
    // (1,0) unlit -> bytes 3..6 are 00 00 00
    assert_eq!(
        &data[3..6],
        &[0x00, 0x00, 0x00],
        "unlit pixel (1,0) is black RGB"
    );
    // (63,0) unlit -> the last pixel of row 0
    assert_eq!(
        &data[63 * 3..63 * 3 + 3],
        &[0x00, 0x00, 0x00],
        "unlit pixel (63,0) is black RGB"
    );
    // (63,31) lit -> the very last triplet of the file
    assert_eq!(
        &data[data.len() - 3..],
        &[0xFF, 0xFF, 0xFF],
        "lit pixel (63,31) is white RGB"
    );
}
