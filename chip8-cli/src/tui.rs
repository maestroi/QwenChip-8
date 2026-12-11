//! The chip8-cli terminal UI: a full-screen ROM list and a game view that
//! draws the 64x32 screen as 64 columns x 16 half-block rows plus a status
//! line (GOAL.md). Terminal state is saved and restored on exit: raw mode is
//! disabled and the cursor is shown again, so the shell's prompt lands on a
//! clean line.

use std::collections::HashMap;
use std::io::{Stdout, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use chip8_core::Chip8;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    style::{self, Color, Print, SetBackgroundColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};

use crate::{hex_key, rom_info};

/// List the `.ch8` files in `dir`, sorted by file name.
pub fn list_roms(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("cannot read ROM directory {}: {e}", dir.display()))?;
    let mut out = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("ROM directory {}: {e}", dir.display()))?;
        let path = entry.path();
        if path.is_file() && path.extension().is_some_and(|ext| ext == "ch8") {
            out.push(path);
        }
    }
    out.sort();
    if out.is_empty() {
        return Err(format!("no .ch8 ROMs found in {}", dir.display()));
    }
    Ok(out)
}

/// Render the framebuffer as 16 rows of 64 half-block characters: each pair
/// of vertically stacked pixels becomes one cell — space / U+2580 (top) /
/// U+2584 (bottom) / U+2588 (both).
pub fn half_block_rows(screen: &[[bool; 64]; 32]) -> Vec<String> {
    let mut rows = Vec::with_capacity(16);
    for r in 0..16 {
        let mut line = String::with_capacity(64);
        for x in 0..64 {
            let top = screen[2 * r][x];
            let bottom = screen[2 * r + 1][x];
            line.push(match (top, bottom) {
                (false, false) => ' ',
                (true, false) => '\u{2580}',
                (false, true) => '\u{2584}',
                (true, true) => '\u{2588}',
            });
        }
        rows.push(line);
    }
    rows
}

/// The status line: the game's keys plus `P pause  Esc back/quit` (GOAL.md
/// wording), and a beep marker while the sound timer is on (no audio output).
pub fn status_line(info: &crate::RomInfo, beep: bool) -> String {
    let mut line = format!("{}   P pause  Esc back/quit", info.keys);
    if beep {
        line.push_str("  \u{266a}");
    }
    line
}

/// Run the TUI: `start` (a ROM path) jumps straight into that game; without
/// it, the ROM list opens first. Always restores the terminal on the way out.
pub fn run(roms_dir: &Path, start: Option<PathBuf>) -> Result<(), String> {
    terminal::enable_raw_mode().map_err(|e| format!("terminal raw mode: {e}"))?;
    let result = run_inner(roms_dir, start);
    if let Err(e) = terminal::disable_raw_mode() {
        eprintln!("chip8-cli: terminal restore: {e}");
    }
    let mut out = std::io::stdout();
    let _ = execute!(out, Clear(ClearType::All), cursor::Show);
    let _ = out.flush();
    result
}

fn run_inner(roms_dir: &Path, start: Option<PathBuf>) -> Result<(), String> {
    let mut out = std::io::stdout();
    execute!(
        out,
        SetForegroundColor(Color::White),
        SetBackgroundColor(Color::Black),
        cursor::Hide
    )
    .map_err(|e| format!("terminal setup: {e}"))?;

    let roms = list_roms(roms_dir)?;
    if let Some(path) = start {
        play_game(&mut out, &path)?;
    }

    let mut selected = 0;
    loop {
        draw_list(&mut out, &roms, selected)?;
        if !event::poll(Duration::from_millis(200)).map_err(|e| format!("input: {e}"))? {
            continue;
        }
        match event::read().map_err(|e| format!("input: {e}"))? {
            Event::Key(key) if key.kind != KeyEventKind::Release => match key.code {
                KeyCode::Up => {
                    selected = (selected + roms.len() - 1) % roms.len();
                    continue; // move only: redraw the list, do not play
                }
                KeyCode::Down => {
                    selected = (selected + 1) % roms.len();
                    continue; // move only: redraw the list, do not play
                }
                KeyCode::Enter => {}
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => return Ok(()),
                _ => continue,
            },
            _ => continue,
        }
        play_game(&mut out, &roms[selected])?; // Esc in the game returns here
    }
}

fn play_game(out: &mut Stdout, path: &Path) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let name = file_name(path);
    let info = rom_info(&name);
    let mut chip = Chip8::new(&bytes).map_err(|e| format!("{name}: {e}"))?;
    let mut paused = false;
    // Terminals send no key-release events, so a key set down on press would
    // be held forever (one 'd' tap would slide the paddle indefinitely and
    // edge-detecting ROMs would freeze). Synthesise the release: a key stays
    // down until HOLD after its last press event, so a tap nudges; a real
    // hold keeps refreshing it through the terminal's auto-repeat and slides.
    let mut held: HashMap<u8, Instant> = HashMap::new();
    const HOLD: Duration = Duration::from_millis(150);

    loop {
        if event::poll(Duration::from_millis(16)).map_err(|e| format!("input: {e}"))? {
            if let Event::Key(key) = event::read().map_err(|e| format!("input: {e}"))? {
                match (key.kind, key.code) {
                    (KeyEventKind::Release, KeyCode::Char(c)) => {
                        if let Some(hex) = hex_key(c) {
                            chip.set_key(hex, false);
                            held.remove(&hex);
                        }
                    }
                    (_, KeyCode::Esc) => return Ok(()),
                    (_, KeyCode::Char('p') | KeyCode::Char('P')) => paused = !paused,
                    (_, KeyCode::Char(c)) => {
                        if let Some(hex) = hex_key(c) {
                            chip.set_key(hex, true);
                            held.insert(hex, Instant::now());
                        }
                    }
                    (_, _) => {}
                }
            }
        }
        let now = Instant::now();
        held.retain(|&hex, since| {
            if now.duration_since(*since) >= HOLD {
                chip.set_key(hex, false); // the synthesised release
                false
            } else {
                true
            }
        });
        if !paused {
            for _ in 0..info.speed {
                chip.step().map_err(|e| format!("{name}: {e}"))?;
            }
            chip.tick();
        }
        draw_game(out, &chip, &info, paused)?;
    }
}

/// Fit `text` into `width` terminal columns: unchanged when it fits, else
/// cut at a word boundary and end with an ellipsis. A list line that would
/// wrap leaves a stray fragment on the next row (the 100-col defect this
/// replaces), so every drawn line must fit the terminal width.
pub fn elide(text: &str, width: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= width {
        return text.to_string();
    }
    if width == 0 {
        return String::new();
    }
    let taken: Vec<char> = chars.into_iter().take(width - 1).collect();
    let mut cut = taken.len();
    for i in (1..taken.len()).rev() {
        if taken[i] == ' ' {
            cut = i;
            break;
        }
    }
    let mut head: String = taken[..cut].iter().collect();
    while head.ends_with(' ') {
        head.pop();
    }
    format!("{head}\u{2026}")
}

fn draw_list(out: &mut Stdout, roms: &[PathBuf], selected: usize) -> Result<(), String> {
    execute!(out, Clear(ClearType::All)).map_err(|e| format!("draw: {e}"))?;
    let (w, h) = terminal::size().map_err(|e| format!("terminal size: {e}"))?;
    let top = h.saturating_sub(roms.len() as u16 + 2) / 2;
    // A row prints at column 2 as marker(1) + space(1) + title field(14) +
    // space(1) + how-to, so the row ends at column 18 + how-to and must stay
    // inside the last column: the description gets w - 19 columns.
    let budget = w.saturating_sub(19) as usize;
    for (i, path) in roms.iter().enumerate() {
        let info = rom_info(&file_name(path));
        let marker = if i == selected { '>' } else { ' ' };
        let howto = elide(&info.howto, budget);
        let line = format!("{marker} {:<14} {}", info.title, howto);
        execute!(
            out,
            cursor::MoveTo(2, top + i as u16),
            Print(line),
            style::ResetColor
        )
        .map_err(|e| format!("draw: {e}"))?;
    }
    // The footer hint prints whole at column 0, so it always begins with its
    // first key name; it is elided only if the terminal is narrower than it.
    let footer = elide("Up/Down move, Enter plays, Esc or q quits", w as usize);
    execute!(
        out,
        cursor::MoveTo(0, top + roms.len() as u16),
        Print(footer),
        style::ResetColor
    )
    .map_err(|e| format!("draw: {e}"))?;
    out.flush().map_err(|e| format!("draw: {e}"))
}

fn draw_game(
    out: &mut Stdout,
    chip: &Chip8,
    info: &crate::RomInfo,
    paused: bool,
) -> Result<(), String> {
    let (w, h) = terminal::size().map_err(|e| format!("terminal size: {e}"))?;
    let x0 = w.saturating_sub(64) / 2;
    let y0 = h.saturating_sub(17) / 2;
    execute!(out, Clear(ClearType::All)).map_err(|e| format!("draw: {e}"))?;
    use std::fmt::Write as _;
    let mut buf = String::new();
    for (i, row) in half_block_rows(chip.screen()).iter().enumerate() {
        let _ = write!(buf, "\x1b[{};{}H{}", y0 + i as u16 + 1, x0 + 1, row);
    }
    let mut status = status_line(info, chip.sound_timer() > 0);
    if paused {
        status.push_str("  PAUSED");
    }
    let _ = write!(buf, "\x1b[{};{}H{}", y0 + 17, x0 + 1, status);
    out.write_all(buf.as_bytes())
        .map_err(|e| format!("draw: {e}"))?;
    out.flush().map_err(|e| format!("draw: {e}"))
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}
