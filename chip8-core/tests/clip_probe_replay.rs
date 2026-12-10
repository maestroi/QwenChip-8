// Clip-probe replay (PLAN 2.12c-iii-d-5d-i-1a-2b-b): replay the FIRST vertical
// clip probe of 5-quirks (ROM addrs 0x430-0x444, file off 0x230-0x244) plus the
// first comparison pair (0x480-0x484) against the DEFAULT-config core via the
// public API (Emulator::new / load_rom / step; no config flips, no quirks
// override). Probe per NOTES i-1a-2a: cursor sprite I=0x9D4 (bytes fe fe fe fe
// 0a 1f, xxd -s 0x7D4 -l 8 roms/5-quirks.ch8); draw (28,29,n=6) overflows the
// bottom edge (clip mode drops rows >= 32), then draw (22,2,n=2) is captured
// by LD V5,VF; comparison 1 is `6000` OFF-preset / `4500` SKIP_NE V5,0 /
// `6001` LD V0,01 (constants OFF=0 ON=1 per quirks-prog.txt).
//
// This test PINS the current observed behaviour (green as written) so 2b-c can
// diff it against the wrap-ON replay; it must never be adjusted to match a
// reference without re-checking against the real ROM.

use chip8_core::Emulator;

fn lit(emu: &Emulator, x: u16, y: u16) -> bool {
    emu.display[y as usize * 64 + x as usize]
}

fn count_lit(emu: &Emulator) -> usize {
    emu.display.iter().filter(|p| **p).count()
}

#[test]
fn vertical_probe_first_comparison_pins_current_values() {
    let mut emu = Emulator::new();
    // Cursor sprite at I=0x9D4, exactly as in roms/5-quirks.ch8 (off 0x7D4).
    emu.memory[0x9D4..0x9DA].copy_from_slice(&[0xFE, 0xFE, 0xFE, 0xFE, 0x0A, 0x1F]);
    // ROM 0x430-0x444 (probe) + 0x480-0x484 (OFF preset, comparison 1):
    //   A9D4 LD I,9D4 | 601C LD V0,1C | 611D LD V1,1D | D016 DRAW V0,V1,6
    //   6016 LD V0,16 | 6102 LD V1,02 | D012 DRAW V0,V1,2 | 85F0 LD V5,VF
    //   6000 LD V0,00 | 4500 SKIP_NE V5,00 | 6001 LD V0,01
    let prog: [u16; 11] = [
        0xA9D4, 0x601C, 0x611D, 0xD016, 0x6016, 0x6102, 0xD012, 0x85F0, 0x6000, 0x4500, 0x6001,
    ];
    let bytes: Vec<u8> = prog.iter().flat_map(|w| w.to_be_bytes()).collect();
    emu.load_rom(&bytes).unwrap();
    // Deliberately NO emu.quirks override: this pins the DEFAULT config.

    // Steps 1-4: LD I / LD V0,28 / LD V1,29 / DRAW (28,29,n=6).
    for _ in 0..4 {
        emu.step();
    }
    // Clip mode: rows 29-31 draw (sprite 0xFE = bits 7..1 -> cols 0-6 ->
    // px 28-34), rows 32-34 are CLIPPED (wrap mode would light row 0 at
    // px 32,34 from sprite row 0x0A). 3 rows x 7 px = 21 lit.
    assert_eq!(
        count_lit(&emu),
        21,
        "rows 29-31 of 0xFE must draw, 7 px each"
    );
    assert!(lit(&emu, 28, 29) && lit(&emu, 34, 31));
    assert!(
        !lit(&emu, 32, 0) && !lit(&emu, 34, 0),
        "bottom overflow must clip, not wrap"
    );
    assert_eq!(
        emu.v[0xF], 0,
        "blank display -> no collision on the overflowing draw"
    );

    // Steps 5-7: LD V0,22 / LD V1,02 / DRAW (22,2,n=2).
    for _ in 0..3 {
        emu.step();
    }
    // (22,2) n=2 lights rows 2-3, px 22-28: no overlap with rows 29-31,
    // so VF stays 0. +2 rows x 7 px = +14 lit.
    assert_eq!(
        count_lit(&emu),
        35,
        "straddling probe adds rows 2-3, 7 px each"
    );
    assert_eq!(emu.v[0xF], 0, "no collision between the probe draws");

    // Step 8: 85F0 LD V5,VF -> V5 = 0 (pinned diverging-chain baseline).
    emu.step();
    assert_eq!(emu.v[5], 0, "V5 captures VF=0 after the vertical probe");

    // Steps 9-11: 6000 LD V0,00 / 4500 SKIP_NE V5,00 / 6001 LD V0,01.
    // V5==0 -> no skip -> V0:=1 (ON).
    for _ in 0..3 {
        emu.step();
    }
    assert_eq!(emu.v[0], 1, "comparison 1: V5==0 -> LD V0,01 (ON) executes");
    assert_eq!(emu.pc, 0x200 + 22, "no skip taken; pc advanced linearly");
}

// 2b-c-1: the wrap:ON dimension — same probe, ONE flip (quirks.wrap = true),
// green pins of the observed values. Computed from the draw arm (wrap via
// %32/%64, no clip) + the real sprite bytes.
#[test]
fn vertical_probe_first_comparison_under_wrap_on_pins_observed_values() {
    let mut emu = Emulator::new();
    emu.quirks.wrap = true; // the ONLY config flip
    emu.memory[0x9D4..0x9DA].copy_from_slice(&[0xFE, 0xFE, 0xFE, 0xFE, 0x0A, 0x1F]);
    let prog: [u16; 11] = [
        0xA9D4, 0x601C, 0x611D, 0xD016, 0x6016, 0x6102, 0xD012, 0x85F0, 0x6000, 0x4500, 0x6001,
    ];
    let bytes: Vec<u8> = prog.iter().flat_map(|w| w.to_be_bytes()).collect();
    emu.load_rom(&bytes).unwrap();

    // Draw (28,29,n=6): rows 29-31 px 28-34; rows 32-34 wrap to rows 0-2:
    // 0xFE -> row 0 px 28-34; 0x0A -> row 1 px 32,34; 0x1F -> row 2 px 31-35.
    // 7*3 + 7 + 2 + 5 = 35 lit; blank display -> VF=0.
    for _ in 0..4 {
        emu.step();
    }
    assert_eq!(count_lit(&emu), 35, "wrap must light rows 0-2, not clip");
    assert!(
        lit(&emu, 28, 0) && lit(&emu, 34, 0),
        "sprite row 0xFE wraps to row 0 (px 28-34)"
    );
    assert!(
        lit(&emu, 32, 1) && lit(&emu, 34, 1) && !lit(&emu, 28, 1),
        "sprite row 0x0A wraps to row 1 (px 32,34 only)"
    );
    assert!(
        lit(&emu, 31, 2) && lit(&emu, 35, 2) && !lit(&emu, 28, 2),
        "sprite row 0x1F wraps to row 2 (px 31-35)"
    );
    assert_eq!(
        emu.v[0xF], 0,
        "blank display -> no collision on the wrap draw"
    );

    // Draw (22,2,n=2): rows 2-3 px 22-28; row 2's wrapped px 31-35 do NOT
    // overlap -> VF stays 0. +14 = 49.
    for _ in 0..3 {
        emu.step();
    }
    assert_eq!(
        count_lit(&emu),
        49,
        "second draw adds rows 2-3 px 22-28 without collision"
    );
    assert_eq!(emu.v[0xF], 0, "no collision with the wrapped pixels");

    emu.step(); // 85F0 LD V5,VF
    assert_eq!(emu.v[5], 0, "V5 captures VF=0 (same as clip mode)");

    // Comparison 1 under wrap:ON is IDENTICAL to the default: V5==0 -> ON.
    for _ in 0..3 {
        emu.step();
    }
    assert_eq!(
        emu.v[0], 1,
        "comparison 1: wrap:ON does NOT change V0=1 (ON)"
    );
    assert_eq!(emu.pc, 0x200 + 22, "no skip taken; pc advanced linearly");
}

// 2b-c-2: the logical_vf_reset-OFF dimension — same probe, ONE flip
// (quirks.logical_vf_reset = false; default is TRUE, lib.rs:37). The quirk
// only touches the 8xy1/2/3 arms (lib.rs:399, x != 0xF); the probe program
// contains none of those (85F0 is 8xy0 LD V5,VF), so every observed value
// must equal the default-config pins above. Verdict input for c-4: the
// logical_vf_reset dimension is RULED OUT for comparison 1.
#[test]
fn vertical_probe_first_comparison_under_logical_vf_reset_off_pins_observed_values() {
    let mut emu = Emulator::new();
    emu.quirks.logical_vf_reset = false; // the ONLY config flip
    emu.memory[0x9D4..0x9DA].copy_from_slice(&[0xFE, 0xFE, 0xFE, 0xFE, 0x0A, 0x1F]);
    let prog: [u16; 11] = [
        0xA9D4, 0x601C, 0x611D, 0xD016, 0x6016, 0x6102, 0xD012, 0x85F0, 0x6000, 0x4500, 0x6001,
    ];
    let bytes: Vec<u8> = prog.iter().flat_map(|w| w.to_be_bytes()).collect();
    emu.load_rom(&bytes).unwrap();

    // Draw (28,29,n=6) in clip mode: rows 29-31 px 28-34 = 21 lit; VF=0.
    for _ in 0..4 {
        emu.step();
    }
    assert_eq!(
        count_lit(&emu),
        21,
        "clip behaviour unchanged by the logical_vf_reset flip"
    );
    assert_eq!(
        emu.v[0xF], 0,
        "draw VF is written unconditionally (not a quirk arm)"
    );

    // Draw (22,2,n=2): rows 2-3 px 22-28, no overlap -> +14 = 35; VF stays 0.
    for _ in 0..3 {
        emu.step();
    }
    assert_eq!(
        count_lit(&emu),
        35,
        "second draw identical to default config"
    );
    assert_eq!(emu.v[0xF], 0, "no collision between the probe draws");

    emu.step(); // 85F0 LD V5,VF
    assert_eq!(emu.v[5], 0, "V5 captures VF=0 (same as default)");

    // Comparison 1 under logical_vf_reset:OFF is IDENTICAL to the default:
    // V5==0 -> no skip -> V0:=1 (ON).
    for _ in 0..3 {
        emu.step();
    }
    assert_eq!(
        emu.v[0], 1,
        "comparison 1: logical_vf_reset:OFF does NOT change V0=1 (ON)"
    );
    assert_eq!(emu.pc, 0x200 + 22, "no skip taken; pc advanced linearly");
}

// 2b-c-3: the d-5b throttle-timing dimension — same probe, same program, but
// driven through run_frame (the v-blank throttle: dt/st tick once per frame,
// <= OPS_PER_FRAME=10 instructions, and a 0xD draw BREAKS the frame loop,
// lib.rs run_frame). No quirk flips. Frame split: f1 = A9D4 601C 611D D016
// (break after the draw), f2 = 6016 6102 D012 (break after the draw), f3 =
// 85F0 6000 4500 6001 (no draw, full budget). Verdict input for c-4: the
// throttle changes WHEN instructions run, not their values — comparison 1
// must still pin V5=0 -> V0=1 (ON).
#[test]
fn vertical_probe_first_comparison_under_throttle_timing_pins_observed_values() {
    let mut emu = Emulator::new();
    emu.dt = 5;
    emu.st = 5; // pin the once-per-frame tick (saturating_sub)
    emu.memory[0x9D4..0x9DA].copy_from_slice(&[0xFE, 0xFE, 0xFE, 0xFE, 0x0A, 0x1F]);
    let prog: [u16; 11] = [
        0xA9D4, 0x601C, 0x611D, 0xD016, 0x6016, 0x6102, 0xD012, 0x85F0, 0x6000, 0x4500, 0x6001,
    ];
    let bytes: Vec<u8> = prog.iter().flat_map(|w| w.to_be_bytes()).collect();
    emu.load_rom(&bytes).unwrap();

    // Frame 1: 4 instructions, then the D016 draw breaks the frame loop.
    // Clip mode: rows 29-31 px 28-34 = 21 lit; blank display -> VF=0.
    emu.run_frame();
    assert_eq!(
        emu.pc, 0x208,
        "frame 1 breaks after the 4th instruction (the draw)"
    );
    assert_eq!(
        count_lit(&emu),
        21,
        "throttle frame 1 draws identically to step()"
    );
    assert_eq!(emu.v[0xF], 0, "blank display -> no collision");
    assert_eq!(emu.dt, 4, "dt ticks exactly once per frame");
    assert_eq!(emu.st, 4, "st ticks exactly once per frame");

    // Frame 2: 3 instructions, D012 breaks again. Rows 2-3 px 22-28, no
    // overlap with rows 29-31 -> +14 = 35; VF stays 0.
    emu.run_frame();
    assert_eq!(
        emu.pc, 0x20E,
        "frame 2 breaks after the 3rd instruction (the draw)"
    );
    assert_eq!(
        count_lit(&emu),
        35,
        "throttle frame 2 adds rows 2-3, no collision"
    );
    assert_eq!(emu.v[0xF], 0, "no collision between the probe draws");
    assert_eq!(emu.dt, 3, "dt ticked again");
    assert_eq!(emu.st, 3, "st ticked again");

    // Frame 3: 85F0 / 6000 / 4500 / 6001 — no draw, full 10-instruction
    // budget; V5:=VF=0, V5==0 -> no skip -> V0:=1 (ON).
    emu.run_frame();
    assert_eq!(
        emu.v[5], 0,
        "V5 captures VF=0 under the throttle, same as step()"
    );
    assert_eq!(
        emu.v[0], 1,
        "comparison 1: V5==0 -> LD V0,01 (ON) under the throttle"
    );
    // The frame consumed its full budget: 4 real instructions (pc -> 0x216)
    // plus 6 zero-padded no-op slots (pc += 2 each) -> 0x222.
    assert_eq!(
        emu.pc, 0x222,
        "4 real instructions + 6 zero no-ops consume the frame budget"
    );
    assert_eq!(emu.dt, 2, "dt ticked once more");
    assert_eq!(emu.st, 2, "st ticked once more");
}
