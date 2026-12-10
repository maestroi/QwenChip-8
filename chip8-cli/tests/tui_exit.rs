//! WS6b TUI raw mode + clean exit: `--tui ROM` must read stdin and exit
//! cleanly (status 0, promptly) when it receives the Esc byte (0x1B).
//!
//! The stdin here is a pipe, not a tty, so the `stty` raw-mode/restore
//! subprocesses must fail gracefully — the exit behaviour itself is what
//! this test asserts. Old code (WS6a) never reads stdin, so the process
//! runs forever and the wait times out (the red state).

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn tui_exits_cleanly_on_esc_from_stdin() {
    let dir = std::env::temp_dir().join("chip8-ws6b");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create scratch dir");
    // 00E0 (clear) repeated: valid ROM, renders blank frames forever.
    let rom = dir.join("blank.ch8");
    std::fs::write(&rom, [0x00, 0xE0]).expect("write test rom");

    let mut child = Command::new(env!("CARGO_BIN_EXE_chip8-cli"))
        .arg("--tui")
        .arg(&rom)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .expect("failed to run chip8-cli --tui");

    child
        .stdin
        .take()
        .expect("piped stdin")
        .write_all(&[0x1B])
        .expect("write Esc to stdin");

    let pid = child.id();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(child.wait());
    });
    let status = match rx.recv_timeout(Duration::from_secs(3)) {
        Ok(status) => status.expect("wait failed"),
        Err(_) => {
            let _ = Command::new("kill").arg(pid.to_string()).status();
            panic!("--tui must exit promptly on Esc from stdin, but it is still running after 3s (WS6a code never reads stdin)");
        }
    };
    assert!(
        status.success(),
        "--tui must exit with status 0 on Esc, got {status:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
