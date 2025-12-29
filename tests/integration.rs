use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::time::Duration;
use wait_timeout::ChildExt;

#[test]
#[ignore]
fn forwards_stdin_to_child_stdout() {
    // Given a shim wrapping cat
    let mut child = Command::new("cargo")
        .args(["run", "-q", "--", "cat"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn shim");

    let mut stdin = child.stdin.take().unwrap();
    let stdout = child.stdout.take().unwrap();
    let mut reader = BufReader::new(stdout);

    // When we write to stdin
    writeln!(stdin, "hello world").unwrap();
    stdin.flush().unwrap();

    // Then we receive it on stdout
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert_eq!(line.trim(), "hello world");

    drop(stdin);
    let status = child.wait().unwrap();
    assert!(status.success());
}

#[test]
#[ignore]
fn kills_child_on_stdin_eof() {
    // Given a shim wrapping a long-running process
    let mut child = Command::new("cargo")
        .args(["run", "-q", "--", "sleep", "60"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn shim");

    // When we close stdin
    std::thread::sleep(Duration::from_millis(100));
    drop(child.stdin.take());

    // Then the shim exits promptly
    let status = child
        .wait_timeout(Duration::from_secs(5))
        .expect("wait failed")
        .expect("shim did not exit within timeout");

    assert!(status.success() || status.code() == Some(0));
}

#[test]
#[ignore]
fn propagates_child_exit_code() {
    // Given a shim wrapping a command that exits with code 42
    let mut child = Command::new("cargo")
        .args(["run", "-q", "--", "sh", "-c", "exit 42"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn shim");

    // Hold stdin open so shim waits for child
    let _stdin = child.stdin.take().unwrap();

    // When the child exits
    let status = child.wait().unwrap();

    // Then the shim exits with the same code
    assert_eq!(status.code(), Some(42));
}

#[test]
#[ignore]
fn forwards_stderr() {
    // Given a shim wrapping a command that writes to stderr
    let mut child = Command::new("cargo")
        .args(["run", "-q", "--", "sh", "-c", "echo error >&2"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn shim");

    let _stdin = child.stdin.take().unwrap();
    let stderr = child.stderr.take().unwrap();
    let mut reader = BufReader::new(stderr);

    // Then we receive stderr output
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    assert_eq!(line.trim(), "error");

    child.wait().unwrap();
}
