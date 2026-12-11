//! Ground-truth test for the ball-loss feedback (PLAN.md fix item: "Losing
//! the ball gives no feedback — the screen clears and bricks silently
//! redraw"). The expected values are measured from the real br8kout ROM,
//! headless with no keys at 7 instructions/frame + one 60 Hz tick: the
//! screen clears to 0 lit pixels at frames 340, 864, 1386, ... (the ball
//! drops, the ROM restarts); between losses the lit count sits at
//! ~289-301 (bricks + ball + paddle) and a brick hit removes <=8 px, so a
//! fall from >= LIT_MIN_BRICKS lit pixels to < LIT_MAX_EMPTY can only be
//! the ball-loss reset.

use chip8_cli::tui::ball_lost_just;
use chip8_core::Chip8;

fn lit(screen: &[[bool; 64]; 32]) -> usize {
    screen.iter().flatten().filter(|&&b| b).count()
}

/// The detection rule against the transitions measured on the real ROM.
#[test]
fn detection_rule_matches_the_measured_rom_transitions() {
    // The two measured loss signatures: 289 lit -> 0 (first loss) and
    // 205 lit -> 0 (later losses, after bricks eroded).
    assert!(
        ball_lost_just(289, 0),
        "first ball loss: 289 lit -> screen cleared"
    );
    assert!(
        ball_lost_just(205, 0),
        "later ball loss: 205 lit -> screen cleared"
    );
    // Not losses: brick erosion over the game (m3 measured 288 -> 162),
    // the serve-hint pixel on a blank screen (f5-f60), the row-by-row
    // intro animation (rising from 0), and the ball in flight (301 -> 300
    // as the ball overlaps the paddle row).
    assert!(
        !ball_lost_just(288, 162),
        "brick erosion is not a ball loss"
    );
    assert!(
        !ball_lost_just(0, 6),
        "the serve hint appears on a blank screen"
    );
    assert!(
        !ball_lost_just(6, 12),
        "the intro animation only adds pixels"
    );
    assert!(
        !ball_lost_just(301, 300),
        "the ball in flight is not a loss"
    );
    // (The thresholds and BALL_LOST_FRAMES are pinned by their doc comment
    // and by the ROM test below — clippy rejects asserting on consts.)
}

/// The real ROM: stepping br8kout with no keys must trip the rule exactly
/// at the measured ball-loss frames — no earlier false positive, no miss.
#[test]
fn real_rom_loses_the_ball_exactly_where_measured() {
    let rom = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/br8kout.ch8"))
        .expect("read roms/br8kout.ch8");
    let mut chip = Chip8::new(&rom).expect("load br8kout");
    let mut prev = lit(chip.screen());
    let mut losses = Vec::new();
    for frame in 0..1500u32 {
        for _ in 0..7 {
            chip.step().expect("step br8kout");
        }
        chip.tick();
        let cur = lit(chip.screen());
        if ball_lost_just(prev, cur) {
            losses.push(frame);
        }
        prev = cur;
    }
    assert_eq!(
        losses,
        vec![340, 864, 1386],
        "deterministic ball-loss frames measured headless on the real ROM"
    );
}
