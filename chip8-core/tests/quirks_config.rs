// Quirk configuration ground truth for roms/5-quirks.ch8 (increment 2.12b).
// Headless the ROM renders its platform menu (the suite's documented
// quirks-platform.png screen: 4 text lines + v4.3 mark) and its test body needs
// keypad input or a preset at 0x1FF, so the ROM cannot discriminate quirk flags
// headless: the menu screen must be identical for all 16 configurations.
// The one observable flip (shift_vf_reset) changes 4-flags, which pins it off.
use chip8_core::{Emulator, Quirks};

const ROM_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../roms/");

fn run(rom: &str, quirks: Quirks) -> Emulator {
    let mut emu = Emulator::new();
    emu.quirks = quirks;
    let bytes = std::fs::read(format!("{ROM_DIR}{rom}")).unwrap();
    emu.load_rom(&bytes).unwrap();
    for _ in 0..5000 {
        emu.run_frame();
    }
    emu
}

fn quirks_of(mask: u8) -> Quirks {
    Quirks {
        wrap: mask & 1 != 0,
        shift_vf_reset: mask & 2 != 0,
        load_store_inc_i: mask & 4 != 0,
        jump_offset: mask & 8 != 0,
        logical_vf_reset: mask & 0x10 != 0,
        shift_vy_into_vx: mask & 0x20 != 0,
    }
}

/// First menu text line ("PICK PLATFORM"), rows y=2..5 at x=6..57, as the ROM
/// renders it headless; pixel-identical to the suite's quirks-platform.png.
const MENU_ROW: [&str; 4] = [
    "##..###.###.#.#.....##..#....#..###.###.###.##..###.",
    "#.#..#..#...##......#.#.#...#.#..#..#...#.#.#.#.###.",
    "##...#..#...#.#.....##..#...###..#..##..#.#.##..#.#.",
    "#...###.###.#.#.....#...###.#.#..#..#...###.#.#.#.#.",
];

#[test]
fn menu_screen_is_quirk_independent() {
    let base = run("5-quirks.ch8", Quirks::default());
    for mask in 0..16u8 {
        let got = run("5-quirks.ch8", quirks_of(mask));
        assert_eq!(
            got.display, base.display,
            "menu screen changed for quirk mask {mask}"
        );
    }
    for (j, want) in MENU_ROW.iter().enumerate() {
        let row: String = (6..58)
            .map(|x| {
                if base.display[2 * 64 + j * 64 + x] {
                    '#'
                } else {
                    '.'
                }
            })
            .collect();
        assert_eq!(row, *want, "menu row {j}");
    }
}

#[test]
fn shift_quirk_flip_changes_flags_screen() {
    // d-5c: shift_vy_into_vx now defaults ON; this test pins shift_vf_reset,
    // so both runs pin the Vy-into-Vx default off to keep the comparison
    // on the VF dimension only.
    let base = run(
        "4-flags.ch8",
        Quirks {
            shift_vy_into_vx: false,
            ..Quirks::default()
        },
    );
    let q = Quirks {
        shift_vf_reset: true,
        shift_vy_into_vx: false,
        ..Quirks::default()
    };
    assert_ne!(
        run("4-flags.ch8", q).display,
        base.display,
        "shift_vf_reset flip must change 4-flags (golden pins it off)"
    );
}
