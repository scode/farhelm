use std::io::Read as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A startup failure must exit while a tethering parent still holds stdin.
///
/// The desktop app no longer tethers its supervisor (it starts it detached);
/// `--exit-on-stdin-close` remains for tests and other parents that tie the
/// supervisor's lifetime to their own, and this keeps its failure path from
/// hanging.
///
/// This pins the reason the tether reader lives on a detached OS thread. A
/// Tokio blocking-pool reader would keep runtime shutdown waiting for EOF and
/// turn the real supervisor error into a permanently wedged child.
///
/// It also pins the form of that error (R-99TQH): a line starting with
/// `Error: `, with no log line after it. This error has no causes, so that
/// line is the last one written. The desktop app finds the reason a supervisor
/// ended by this form, and its own tests write the form themselves, so only
/// this one notices when the real program changes it.
#[farhelm_testtrace::test]
fn supervisor_startup_failure_is_not_held_open_by_the_stdin_tether() {
    let root = farhelm_teststate::tempdir().unwrap();
    let blocking_file = root.path().join("not-a-directory");
    std::fs::write(&blocking_file, b"fixture").unwrap();
    let state_dir = blocking_file.join("state");
    let mut child = Command::new(env!("CARGO_BIN_EXE_farhelm"))
        .args(["supervisor", "run", "--exit-on-stdin-close", "--state-dir"])
        .arg(&state_dir)
        // Either variable makes the program print a backtrace below its error.
        .env_remove("RUST_BACKTRACE")
        .env_remove("RUST_LIB_BACKTRACE")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _stdin_kept_open = child.stdin.take().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);

    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(!status.success());
            break;
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            let _ = child.wait();
            panic!("supervisor startup failure remained blocked on its open stdin tether");
        }
        // sleep-ok: observe child exit while retaining open stdin, which is the regression's premise.
        std::thread::sleep(Duration::from_millis(20));
    }

    let mut written = String::new();
    let mut stderr = child.stderr.take().unwrap();
    stderr.read_to_string(&mut written).unwrap();
    let last = written.lines().last().unwrap_or_default();
    assert!(
        last.starts_with("Error: ") && last.contains("os error"),
        "the error is the last thing written: {written}"
    );
}
