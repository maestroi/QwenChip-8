//! chip8-cli library target: exposes the headless module so integration
//! tests (`tests/`) can exercise it. The binary (`main.rs`) stays the only
//! place that touches argv/files; `headless` does the frame loop and PPM
//! encoding (ARCHITECTURE.md: chip8-cli is the only I/O crate).

pub mod headless;
