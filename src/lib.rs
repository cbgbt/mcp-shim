//! Process wrapper that terminates children on stdin EOF.
//!
//! Provides transparent stdio forwarding for MCP servers while ensuring
//! child processes are killed when the parent connection closes.

use nix::sys::signal::{self, Signal};
use nix::unistd::Pid;
use snafu::{ResultExt, Snafu};
use std::io::Read;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;
use tokio::signal::unix::{SignalKind, signal as unix_signal};
use tokio::sync::mpsc;

/// Runs the shim with the given command and arguments.
pub async fn run(cmd: &str, args: &[String]) -> Result<i32, RunError> {
    use run_error::*;

    let mut child = Command::new(cmd)
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .process_group(0)
        .spawn()
        .context(SpawnChildSnafu)?;

    let child_pid = Pid::from_raw(child.id().ok_or(RunError::NoChildPid)? as i32);

    let mut child_stdin = child.stdin.take().unwrap();
    let child_stdout = child.stdout.take().unwrap();
    let child_stderr = child.stderr.take().unwrap();

    let (tx, mut rx) = mpsc::channel::<Vec<u8>>(16);

    std::thread::spawn(move || {
        let mut stdin = std::io::stdin().lock();
        let mut buf = [0u8; 8192];
        loop {
            match stdin.read(&mut buf) {
                Ok(0) | Err(_) => {
                    drop(tx);
                    return;
                }
                Ok(n) => {
                    if tx.blocking_send(buf[..n].to_vec()).is_err() {
                        return;
                    }
                }
            }
        }
    });

    let stdout_task = tokio::spawn(forward_output(child_stdout, tokio::io::stdout()));
    let stderr_task = tokio::spawn(forward_output(child_stderr, tokio::io::stderr()));
    let signal_task = tokio::spawn(forward_signals(child_pid));

    let exit_code;
    loop {
        tokio::select! {
            status = child.wait() => {
                let status = status.context(WaitChildSnafu)?;
                exit_code = status.code().unwrap_or(1);
                break;
            }
            data = rx.recv() => {
                match data {
                    Some(buf) => {
                        let _ = child_stdin.write_all(&buf).await;
                        let _ = child_stdin.flush().await;
                    }
                    None => {
                        let _ = signal::killpg(child_pid, Signal::SIGTERM);
                        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                        let _ = signal::killpg(child_pid, Signal::SIGKILL);
                        let status = child.wait().await.context(WaitChildSnafu)?;
                        exit_code = status.code().unwrap_or(0);
                        break;
                    }
                }
            }
        }
    }

    stdout_task.abort();
    stderr_task.abort();
    signal_task.abort();

    Ok(exit_code)
}

async fn forward_output<R, W>(mut reader: R, mut writer: W)
where
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    let mut buf = [0u8; 8192];
    loop {
        match reader.read(&mut buf).await {
            Ok(0) | Err(_) => return,
            Ok(n) => {
                if writer.write_all(&buf[..n]).await.is_err() {
                    return;
                }
                let _ = writer.flush().await;
            }
        }
    }
}

async fn forward_signals(child_pid: Pid) {
    let mut sigterm = unix_signal(SignalKind::terminate()).unwrap();
    let mut sigint = unix_signal(SignalKind::interrupt()).unwrap();
    let mut sighup = unix_signal(SignalKind::hangup()).unwrap();

    loop {
        tokio::select! {
            _ = sigterm.recv() => { let _ = signal::killpg(child_pid, Signal::SIGTERM); }
            _ = sigint.recv() => { let _ = signal::killpg(child_pid, Signal::SIGINT); }
            _ = sighup.recv() => { let _ = signal::killpg(child_pid, Signal::SIGHUP); }
        }
    }
}

#[derive(Debug, Snafu)]
#[snafu(module)]
pub enum RunError {
    #[snafu(display("Failed to spawn child process"))]
    SpawnChild { source: std::io::Error },

    #[snafu(display("Child process has no PID"))]
    NoChildPid,

    #[snafu(display("Failed to wait for child process"))]
    WaitChild { source: std::io::Error },
}
