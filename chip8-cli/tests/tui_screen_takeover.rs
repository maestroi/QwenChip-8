//! T1 screen takeover: the TUI must take over the WHOLE screen over SSH.
//! Ground truth: standard xterm control sequences (xterm(7) man page, the
//! documented escape codes): `\x1b[?1049h` enters the alternate screen buffer,
//! `\x1b[2J` erases the display, `\x1b[?1049l` leaves it — so the shell's own
//! screen (prompt, no leftover glyphs) comes back on exit. In raw mode ONLCR is
//! off, so a bare '\n' does NOT return the cursor to column 0: every rendered
//! row must be carriage-returned ('\r' before '\n') or rows wrap/offset — the
//! measured T1 defect. This test FAILS on the pre-fix code: no 1049h/1049l and
//! bare '\n' row separators in the frame stream.

use std::process::Command;

/// Python harness: fork a pty, exec the binary, drain ~1s of frames, send Esc,
/// report the takeover metrics as key=value lines.
const HARNESS: &str = r#"
import os, pty, select, sys, time

binpath, rom = sys.argv[1], sys.argv[2]
pid, fd = pty.fork()
if pid == 0:
    os.execv(binpath, [binpath, "--tui", rom])
    os._exit(127)

def drain(t):
    buf = b""
    end = time.time() + t
    while time.time() < end:
        r, _, _ = select.select([fd], [], [], 0.05)
        if fd in r:
            try:
                d = os.read(fd, 65536)
            except OSError:
                break
            if not d:
                break
            buf += d
    return buf

data = drain(1.0)
os.write(fd, b"\x1b")
data += drain(0.5)

status = None
deadline = time.time() + 2.0
while time.time() < deadline:
    p, st = os.waitpid(pid, os.WNOHANG)
    if p == pid:
        status = os.waitstatus_to_exitcode(st)
        break
    data += drain(0.05)
if status is None:
    os.kill(pid, 9)
    os.waitpid(pid, 0)
    status = -1
os.close(fd)

enter_alt = data.startswith(b"\x1b[?1049h")
clear = b"\x1b[2J" in data[:64]
leave_alt = b"\x1b[?1049l" in data
bare_nl = any(
    data[i] == 0x0A and (i == 0 or data[i - 1] != 0x0D) for i in range(len(data))
)
print("EXIT=%d" % status)
print("ENTER_ALT=%d" % (1 if enter_alt else 0))
print("CLEAR=%d" % (1 if clear else 0))
print("LEAVE_ALT=%d" % (1 if leave_alt else 0))
print("BARE_NL=%d" % (1 if bare_nl else 0))
ok = status == 0 and enter_alt and clear and leave_alt and not bare_nl
sys.exit(0 if ok else 1)
"#;

fn run_tui_under_pty() -> String {
    let dir = std::env::temp_dir().join("chip8-tui-takeover-test");
    std::fs::create_dir_all(&dir).unwrap();
    let script = dir.join("harness.py");
    std::fs::write(&script, HARNESS).unwrap();
    let rom = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../roms/br8kout.ch8");
    assert!(rom.exists(), "test ROM missing: {}", rom.display());
    let out = Command::new("python3")
        .arg(script)
        .arg(env!("CARGO_BIN_EXE_chip8-cli"))
        .arg(rom)
        .output()
        .expect("python3 must be available to drive the pty harness");
    let report = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(
        out.status.success(),
        "screen-takeover harness failed (report below):\n{report}\nstderr:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    report
}

fn metric(report: &str, key: &str) -> i64 {
    for line in report.lines() {
        if let Some(v) = line.strip_prefix(&format!("{key}=")) {
            return v
                .trim()
                .parse()
                .unwrap_or_else(|_| panic!("bad {key} value in harness report: {line:?}"));
        }
    }
    panic!("harness report missing {key}: {report}");
}

/// The TUI must take over the whole screen: enter the alternate screen and
/// clear at start, carriage-return every rendered row (raw mode has no ONLCR),
/// and leave the alternate screen on exit so the shell comes back clean.
#[test]
fn tui_takes_over_the_whole_screen() {
    let report = run_tui_under_pty();
    assert_eq!(
        metric(&report, "ENTER_ALT"),
        1,
        "must enter the alternate screen (\\x1b[?1049h) as the first output: {report}"
    );
    assert_eq!(
        metric(&report, "CLEAR"),
        1,
        "must erase the display (\\x1b[2J) at start: {report}"
    );
    assert_eq!(
        metric(&report, "BARE_NL"),
        0,
        "every rendered row must be carriage-returned ('\\r' before '\\n') — \
         raw mode does not wrap to column 0 on a bare newline: {report}"
    );
    assert_eq!(
        metric(&report, "LEAVE_ALT"),
        1,
        "must leave the alternate screen (\\x1b[?1049l) on exit so the shell \
         screen returns clean: {report}"
    );
    assert_eq!(
        metric(&report, "EXIT"),
        0,
        "--tui must exit 0 on Esc: {report}"
    );
}
