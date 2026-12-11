//! chip8-cli tests: keypad map, per-ROM speeds, keys-file parsing, PPM writer,
//! ROM metadata, argument parsing.
//!
//! Reference values: GOAL.md (COSMAC VIP keypad map; br8kout 7 / danm8ku 1000 /
//! default 15 instructions per frame) and the Netpbm P6 format (header
//! `P6\n64 32\n255`, one byte per pixel).

use std::path::PathBuf;

use chip8_cli::{
    help_text, hex_key, parse_args, parse_keys, ppm_bytes, rom_info, speed_for, KeyInput, Mode,
};

/// GOAL.md: keyboard `1 2 3 4 / Q W E R / A S D F / Z X C V`
/// = hex `1 2 3 C / 4 5 6 D / 7 8 9 E / A 0 B F`, lower and upper case.
#[test]
fn hex_key_cosmac_vip_map() {
    let expect: &[(char, u8)] = &[
        ('1', 1),
        ('2', 2),
        ('3', 3),
        ('4', 0xC),
        ('q', 4),
        ('w', 5),
        ('e', 6),
        ('r', 0xD),
        ('a', 7),
        ('s', 8),
        ('d', 9),
        ('f', 0xE),
        ('z', 0xA),
        ('x', 0),
        ('c', 0xB),
        ('v', 0xF),
    ];
    for &(k, hex) in expect {
        assert_eq!(hex_key(k), Some(hex), "key {k:?}");
        assert_eq!(
            hex_key(k.to_ascii_uppercase()),
            Some(hex),
            "upper-case {k:?}"
        );
    }
    assert_eq!(hex_key('p'), None, "p is pause, not a game key");
    assert_eq!(hex_key('9'), None, "digits 5-9 are not game keys");
}

/// GOAL.md: br8kout 7, danm8ku 1000, everything else 15.
#[test]
fn speed_per_rom() {
    assert_eq!(speed_for("br8kout.ch8"), 7);
    assert_eq!(speed_for("danm8ku.ch8"), 1000);
    assert_eq!(speed_for("2-ibm-logo.ch8"), 15);
    assert_eq!(speed_for("7-beep.ch8"), 15);
    assert_eq!(speed_for("unknown.rom"), 15);
}

/// keys.txt lines: frame number, keyboard key, press/release.
#[test]
fn parse_keys_file() {
    let text = "# drive the paddle\n10 a press\n20 d release\n";
    let keys = parse_keys(text).expect("valid keys file");
    assert_eq!(
        keys,
        vec![
            KeyInput {
                frame: 10,
                key: 'a',
                pressed: true
            },
            KeyInput {
                frame: 20,
                key: 'd',
                pressed: false
            },
        ]
    );
    assert!(parse_keys("").is_ok(), "empty script is fine");
    assert!(
        parse_keys("not a valid line").is_err(),
        "garbage must error"
    );
    assert!(parse_keys("10 a sideways").is_err(), "bad state must error");
    assert!(parse_keys("10 p press").is_err(), "non-game key must error");
    assert!(
        parse_keys("x a press").is_err(),
        "non-number frame must error"
    );
}

/// Netpbm P6 (T2, re-recorded): header `P6\n64 32\n255\n`, then one RGB
/// triplet per pixel — the real P6 binary format (the old 1-byte/px 2061-byte
/// golden was our own invalid output; spec values in tests/ppm_valid.rs).
#[test]
fn ppm_is_p6_64x32() {
    let mut screen = [[false; 64]; 32];
    screen[0][0] = true;
    let bytes = ppm_bytes(&screen);
    let header = b"P6\n64 32\n255\n";
    assert_eq!(&bytes[..header.len()], header, "PPM header");
    assert_eq!(
        bytes.len(),
        header.len() + 64 * 32 * 3,
        "P6 stores RGB triplets (3 bytes per pixel)"
    );
    assert_eq!(
        &bytes[header.len()..header.len() + 3],
        &[0xFF, 0xFF, 0xFF],
        "lit pixel is white RGB"
    );
    assert_eq!(
        &bytes[header.len() + 3..header.len() + 6],
        &[0x00, 0x00, 0x00],
        "unlit pixel is black RGB"
    );
    assert_eq!(
        &bytes[header.len() + 3 * 64..header.len() + 3 * 64 + 3],
        &[0x00, 0x00, 0x00],
        "pixel (0,1) is black RGB"
    );
}

/// ROM metadata table: titles from the chip8Archive, speeds per GOAL.md.
#[test]
fn rom_metadata() {
    let br8 = rom_info("br8kout.ch8");
    assert_eq!(br8.title, "Br8kout");
    assert!(
        br8.howto.to_ascii_lowercase().contains("paddle"),
        "br8kout howto mentions the paddle"
    );
    assert_eq!(br8.speed, 7);
    assert!(
        br8.keys.to_ascii_lowercase().contains('a') && br8.keys.contains('D'),
        "br8kout keys are A and D"
    );
    let danm = rom_info("danm8ku.ch8");
    assert_eq!(danm.title, "Danm8ku");
    assert_eq!(danm.speed, 1000);
    let unknown = rom_info("mystery.ch8");
    assert_eq!(unknown.speed, 15, "default speed");
    assert!(!unknown.title.is_empty());
}

/// `--headless --frames N --screenshot out.ppm ROM` parses; speed defaults
/// per-ROM and `--speed N` overrides.
#[test]
fn parse_args_headless() {
    let args: Vec<String> = [
        "--headless",
        "--frames",
        "300",
        "--screenshot",
        "/tmp/opencode/skel.ppm",
        "roms/br8kout.ch8",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let mode = parse_args(&args).expect("valid headless args");
    match mode {
        Mode::Play {
            rom,
            headless: Some(h),
        } => {
            assert_eq!(rom, PathBuf::from("roms/br8kout.ch8"));
            assert_eq!(h.frames, 300);
            assert_eq!(h.screenshot, PathBuf::from("/tmp/opencode/skel.ppm"));
            assert_eq!(h.speed, 7, "br8kout default speed");
            assert!(h.keys.is_empty());
        }
        other => panic!("expected headless Play, got {other:?}"),
    }

    // --keys reads the file at parse time: create a real one.
    let keys_path = "/tmp/opencode/cli-test-keys.txt";
    std::fs::write(keys_path, "3 a press\n").expect("write test keys file");
    let args2: Vec<String> = [
        "--headless",
        "--frames",
        "5",
        "--screenshot",
        "/tmp/opencode/x.ppm",
        "--speed",
        "42",
        "--keys",
        keys_path,
        "roms/br8kout.ch8",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    match parse_args(&args2).expect("valid args with --keys") {
        Mode::Play {
            headless: Some(h), ..
        } => {
            assert_eq!(h.speed, 42, "--speed overrides the per-ROM default");
            assert_eq!(
                h.keys,
                vec![KeyInput {
                    frame: 3,
                    key: 'a',
                    pressed: true
                }],
                "keys file parsed into the run"
            );
        }
        other => panic!("expected headless Play, got {other:?}"),
    }
}

/// Missing required headless arguments are errors, not panics.
#[test]
fn parse_args_errors() {
    let args: Vec<String> = ["--headless", "--frames", "300"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert!(
        parse_args(&args).is_err(),
        "headless without --screenshot must error"
    );
    let args2: Vec<String> = ["--frames", "not-a-number"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    assert!(parse_args(&args2).is_err(), "bad frame count must error");
    let args3: Vec<String> = [
        "--headless",
        "--frames",
        "5",
        "--screenshot",
        "/tmp/opencode/x.ppm",
        "--keys",
        "/tmp/opencode/does-not-exist.txt",
        "roms/br8kout.ch8",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert!(parse_args(&args3).is_err(), "missing keys file must error");
}

/// --help carries the keypad map (GOAL convention: everywhere).
#[test]
fn help_text_carries_keypad_map() {
    let help = help_text();
    for frag in [
        "1 2 3 4", "Q W E R", "A S D F", "Z X C V", "1 2 3 C", "A 0 B F",
    ] {
        assert!(help.contains(frag), "--help must contain {frag:?}");
    }
}
