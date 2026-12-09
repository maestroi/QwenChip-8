// 3.1a Scripted input parser: lines "frame key press|release" (key = hex digit 0-f),
// format per PLAN.md 3.1a / TOOLS.md. Fixture values follow that documented format.
use chip8_core::parse_key_script;

#[test]
fn parses_valid_fixture() {
    let fixture = "0 1 press\n120 a release\n";
    let events = parse_key_script(fixture).expect("valid fixture parses");
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].frame, 0);
    assert_eq!(events[0].key, 0x1);
    assert!(events[0].press);
    assert_eq!(events[1].frame, 120);
    assert_eq!(events[1].key, 0xa);
    assert!(!events[1].press);
}

#[test]
fn blank_and_empty_lines_are_skipped() {
    let events = parse_key_script("\n\n3 f press\n\n").expect("blank lines skipped");
    assert_eq!(events.len(), 1);
    assert_eq!(
        (events[0].frame, events[0].key, events[0].press),
        (3, 0xf, true)
    );
}

#[test]
fn non_hex_key_is_rejected() {
    assert!(parse_key_script("5 g press").is_err());
}

#[test]
fn unknown_action_is_rejected() {
    assert!(parse_key_script("5 3 up").is_err());
}

#[test]
fn non_numeric_frame_is_rejected() {
    assert!(parse_key_script("abc 3 press").is_err());
}

#[test]
fn wrong_field_count_is_rejected() {
    assert!(parse_key_script("120 1").is_err());
    assert!(parse_key_script("120 1 press extra").is_err());
}
