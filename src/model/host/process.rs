//! Collect a caller-selected checker's output and termination status.

use super::{CodeSnapshot, snapshot_code};
use std::{
    fs::File,
    io::{self, Read},
    path::Path,
    process::{Child, Command, ExitStatus, Output},
    thread,
    time::{Duration, Instant, SystemTime},
};
use tempfile::NamedTempFile;

#[derive(Debug)]
pub enum Execution {
    Completed(Output),
    TimedOut { stdout: Vec<u8>, stderr: Vec<u8> },
    NotStarted(io::Error),
}

// Use independent file positions for the collector and checker. A descendant
// can inherit the writer without blocking collection or sharing the reader's seek.
fn capture_file() -> io::Result<(File, File)> {
    let reader = NamedTempFile::new()?;
    let writer = reader.reopen()?;
    Ok((reader.into_file(), writer))
}

fn captured(reader: File) -> io::Result<Vec<u8>> {
    let length = reader.metadata()?.len();
    let mut bytes = Vec::new();
    reader.take(length).read_to_end(&mut bytes)?;
    Ok(bytes)
}

pub(crate) fn terminate(child: &mut Child, group: bool) -> io::Result<()> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if group {
        let pid = rustix::process::Pid::from_child(child);
        match rustix::process::kill_process_group(pid, rustix::process::Signal::KILL) {
            Ok(()) | Err(rustix::io::Errno::SRCH) => return Ok(()),
            Err(error) => return Err(error.into()),
        }
    }
    let _ = group;
    child.kill()
}

fn wait(child: &mut Child, timeout: Duration, group: bool) -> io::Result<Option<ExitStatus>> {
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Ok(Some(status)),
            Ok(None) => (),
            Err(error) => {
                if terminate(child, group).is_ok() {
                    child.wait()?;
                }
                return Err(error);
            }
        }
        let remaining = timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            terminate(child, group)?;
            child.wait()?;
            return Ok(None);
        }
        thread::sleep(remaining.min(Duration::from_millis(10)));
    }
}

/// Redirect stdout and stderr to private files. On timeout, kill and reap the
/// selected child, then collect the bytes present even if descendants still run.
/// Capture and wait errors are returned separately from a failure to spawn.
pub fn collect(command: Command, timeout: Duration) -> io::Result<Execution> {
    collect_inner(command, timeout, false)
}

/// Bound the worker and processes remaining in its Unix process group.
/// A supervisor still owns containment if a descendant leaves that group.
pub(crate) fn collect_group(command: Command, timeout: Duration) -> io::Result<Execution> {
    collect_inner(command, timeout, true)
}

fn collect_inner(mut command: Command, timeout: Duration, group: bool) -> io::Result<Execution> {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if group {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let (stdout, stdout_writer) = capture_file()?;
    let (stderr, stderr_writer) = capture_file()?;
    command.stdout(stdout_writer).stderr(stderr_writer);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => return Ok(Execution::NotStarted(error)),
    };
    // The collector has no input to send through a caller-requested stdin pipe.
    drop(child.stdin.take());
    let status = wait(&mut child, timeout, group)?;
    let stdout = captured(stdout)?;
    let stderr = captured(stderr)?;
    Ok(match status {
        Some(status) => Execution::Completed(Output {
            status,
            stdout,
            stderr,
        }),
        None => Execution::TimedOut { stdout, stderr },
    })
}

/// The caller interprets the execution and writes its evidence to the reserved file.
pub struct CheckedExecution {
    pub receipt: File,
    pub before: CodeSnapshot,
    pub after: io::Result<CodeSnapshot>,
    pub execution: Execution,
    pub started_at: SystemTime,
    pub finished_at: SystemTime,
}

/// Check the selected files before reserving the supplied receipt path, then run
/// the literal command in the canonical source root. The reservation survives
/// all errors after creation, including a caller's decision to reject the run.
pub fn run_checked(
    root: &Path,
    files: &[&str],
    receipt: &Path,
    mut command: Command,
    timeout: Duration,
) -> io::Result<CheckedExecution> {
    let root = root.canonicalize()?;
    let before = snapshot_code(&root, files)?;
    let receipt = File::options().write(true).create_new(true).open(receipt)?;
    command.current_dir(&root);
    let started_at = SystemTime::now();
    let execution = collect(command, timeout)?;
    let finished_at = SystemTime::now();
    let after = snapshot_code(&root, files);
    Ok(CheckedExecution {
        receipt,
        before,
        after,
        execution,
        started_at,
        finished_at,
    })
}

#[cfg(test)]
mod tests;
