//! 64x32 monochrome framebuffer (documented CHIP-8 resolution: Wikipedia
//! "CHIP-8", Graphics and sound). Thin slice per PLAN.md Phase 0a: the
//! `pixel`/`set`/`clear` primitives; XOR sprite drawing lands with the
//! Phase 1/2 increments (clip vs wrap is a [`crate::quirks::Quirks`] flag).

/// Screen width in pixels.
pub const WIDTH: usize = 64;

/// Screen height in pixels.
pub const HEIGHT: usize = 32;

/// 64x32 framebuffer: `true` = lit pixel. Out-of-range coordinates are a
/// documented no-op on [`Screen::set`] and read back `false` on
/// [`Screen::pixel`] (sprites may legally reach past the edge; the draw
/// increment decides wrap vs clip).
#[derive(Debug, Clone)]
pub struct Screen {
    pixels: [[bool; WIDTH]; HEIGHT],
}

// Manual: std only implements Default for arrays up to length 32, and
// `[bool; 64]` is longer.
impl Default for Screen {
    fn default() -> Self {
        Self {
            pixels: [[false; WIDTH]; HEIGHT],
        }
    }
}

impl Screen {
    /// Blank framebuffer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Blank every pixel.
    pub fn clear(&mut self) {
        self.pixels = [[false; WIDTH]; HEIGHT];
    }

    /// Light pixel (x, y). Ignored when off-screen.
    pub fn set(&mut self, x: u8, y: u8) {
        if (x as usize) < WIDTH && (y as usize) < HEIGHT {
            self.pixels[y as usize][x as usize] = true;
        }
    }

    /// Read pixel (x, y); off-screen reads `false`.
    #[must_use]
    pub fn pixel(&self, x: u8, y: u8) -> bool {
        (x as usize) < WIDTH && (y as usize) < HEIGHT && self.pixels[y as usize][x as usize]
    }
}
