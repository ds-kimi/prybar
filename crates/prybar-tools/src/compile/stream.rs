//! studiomdl with its output handed over line by line, so a window can
//! show the log while the compile runs, and stop it on request.

use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use super::kept::Kept;
use super::{compile_command, CompileReport};
use crate::runner::Runner;
use crate::{process, ToolError};

/// A line with no newline in sight is cut here so one never fills memory.
const MAX_LINE: u64 = 64 << 10;
/// How often a quiet compile looks at the cancel flag.
const POLL: Duration = Duration::from_millis(50);
/// How long the last lines of a stopped compile are waited for.
const DRAIN: Duration = Duration::from_secs(1);

/// Runs studiomdl, calling `on_line` for each output line (stdout and
/// stderr, in arrival order). Setting `cancel` kills the compile; the
/// report then says what was printed until then.
pub fn compile_streamed(
    runner: &Runner,
    (studiomdl, game_dir, qc): (&Path, &Path, &Path),
    on_line: &mut dyn FnMut(&str),
    cancel: &AtomicBool,
) -> Result<CompileReport, ToolError> {
    let kept = Kept::new(game_dir);
    let mut child = compile_command(runner, studiomdl, game_dir, qc)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| ToolError::Spawn {
            exe: studiomdl.to_path_buf(),
            source,
        })?;
    let (tx, rx) = mpsc::channel();
    if let Some(out) = child.stdout.take() {
        pipe(out, tx.clone());
    }
    if let Some(err) = child.stderr.take() {
        pipe(err, tx);
    }
    pump(&mut child, kept, &rx, on_line, cancel)
}

/// Reads one pipe on its own thread so neither stream blocks the other.
fn pipe(src: impl Read + Send + 'static, tx: Sender<String>) {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(src);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match (&mut reader).take(MAX_LINE).read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {}
            }
            let line = String::from_utf8_lossy(&buf);
            if tx
                .send(line.trim_end_matches(['\r', '\n']).to_owned())
                .is_err()
            {
                break;
            }
        }
    });
}

/// Keeps what arrives until the pipes close. After a cancel they get
/// `DRAIN` at most: a process that outlived the kill may hold them open.
fn pump(
    child: &mut Child,
    mut kept: Kept,
    rx: &mpsc::Receiver<String>,
    on_line: &mut dyn FnMut(&str),
    cancel: &AtomicBool,
) -> Result<CompileReport, ToolError> {
    let mut killed: Option<Instant> = None;
    while killed.is_none_or(|at| at.elapsed() < DRAIN) {
        if killed.is_none() && cancel.load(Ordering::Relaxed) {
            process::kill_tree(child);
            killed = Some(Instant::now());
        }
        match rx.recv_timeout(POLL) {
            Ok(line) => {
                on_line(&line);
                kept.add(&line);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = child.wait().map_err(|source| ToolError::Io {
        path: "studiomdl".into(),
        source,
    })?;
    Ok(kept.report(status))
}
