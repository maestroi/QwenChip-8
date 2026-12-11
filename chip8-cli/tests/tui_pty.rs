//! Ground truth: `--tui` must run on a REAL terminal. QA found stty() used
//! Command::output(), whose child does not inherit stdin, so `stty -g` failed
//! on every terminal and --tui exited 1 even under a pty. This test forks a
//! real pty (python3 `pty` module, documented stdlib), runs the built binary
//! with `--tui roms/br8kout.ch8`, sends 'a'/'d' then Esc, and asserts:
//! exit 0, half-block frames rendered (>=0x80 bytes + \x1b[H redraws), and
//! the terminal restored (ECHO and ICANON back on). Fails on the old code.

use std::process::Command;

/// Python harness: fork a pty, exec the binary, drive keys, report metrics.
const HARNESS: &str = r#"
import os, pty, select, sys, termios, time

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

data = drain(0.4)
for key in (b"a", b"d", b"\x1b"):
    os.write(fd, key)
    data += drain(0.35)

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

attrs = termios.tcgetattr(fd)
echo = 1 if attrs[3] & termios.ECHO else 0
icanon = 1 if attrs[3] & termios.ICANON else 0
os.close(fd)

glyphs = sum(1 for b in data if b >= 0x80)
home = data.count(b"\x1b[H")
print("EXIT=%d" % status)
print("GLYPHS=%d" % glyphs)
print("HOME=%d" % home)
print("ECHO=%d" % echo)
print("ICANON=%d" % icanon)
sys.exit(0 if status == 0 and glyphs > 0 and home > 0 and echo and icanon else 1)
"#;

fn run_tui_under_pty() -> String {
    let dir = std::env::temp_dir().join("chip8-tui-pty-test");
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
        "pty harness failed (report below):\n{report}\nstderr:\n{}",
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

/// The TUI must actually run on a real terminal: exit 0 on Esc, render
/// half-block frames, and restore the terminal (ECHO + ICANON back on).
#[test]
fn tui_runs_under_a_real_pty() {
    let report = run_tui_under_pty();
    assert_eq!(
        metric(&report, "EXIT"),
        0,
        "--tui must exit 0 on Esc: {report}"
    );
    assert!(
        metric(&report, "GLYPHS") > 0,
        "must render half-block glyphs: {report}"
    );
    assert!(
        metric(&report, "HOME") > 0,
        "must emit \\x1b[H frame redraws: {report}"
    );
    assert_eq!(
        metric(&report, "ECHO"),
        1,
        "terminal ECHO must be restored: {report}"
    );
    assert_eq!(
        metric(&report, "ICANON"),
        1,
        "terminal ICANON must be restored: {report}"
    );
}
