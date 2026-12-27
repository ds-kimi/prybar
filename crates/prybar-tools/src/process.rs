//! A tool run to its end, a deadline or a cancel.

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::ToolError;

/// More than any reason for a failure needs.
const MAX_LOG: u64 = 8 << 20;
const POLL: Duration = Duration::from_millis(50);

/// Runs `cmd` until it exits, `limit` passes or `cancel` is set; whether
/// it succeeded and what it printed. The log goes to the file `log`, not
/// a pipe, so a chatty tool cannot fill the pipe and block before the
/// deadline is checked.
pub fn run(
    cmd: &mut Command,
    log: &Path,
    limit: Duration,
    cancel: &AtomicBool,
) -> Result<(bool, Vec<u8>), ToolError> {
    let io = |e| ToolError::io(log, e);
    let out = std::fs::File::create(log).map_err(io)?;
    let err = out.try_clone().map_err(io)?;
    let exe = cmd.get_program().into();
    cmd.stdin(Stdio::null()).stdout(out).stderr(err);
    no_window(cmd);
    let mut child = cmd
        .spawn()
        .map_err(|source| ToolError::Spawn { exe, source })?;
    let status = wait(&mut child, limit, cancel).map_err(io)??;
    let mut said = Vec::new();
    let mut file = std::fs::File::open(log).map_err(io)?;
    // The end: that is where a tool says how it went.
    let size = file.metadata().map_err(io)?.len();
    let from = SeekFrom::Start(size.saturating_sub(MAX_LOG));
    file.seek(from).map_err(io)?;
    file.take(MAX_LOG).read_to_end(&mut said).map_err(io)?;
    Ok((status.success(), said))
}

fn wait(
    child: &mut Child,
    limit: Duration,
    cancel: &AtomicBool,
) -> std::io::Result<Result<ExitStatus, ToolError>> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Ok(status));
        }
        let cancelled = cancel.load(Ordering::Relaxed);
        if cancelled || start.elapsed() > limit {
            kill_tree(child);
            let _ = child.wait();
            return Ok(Err(match cancelled {
                true => ToolError::Cancelled,
                false => ToolError::Timeout(limit.as_secs()),
            }));
        }
        std::thread::sleep(POLL);
    }
}

/// Ends `child` and, on Windows, what it started: a wrapper script or a
/// launcher would otherwise leave the real tool running.
pub(crate) fn kill_tree(child: &mut Child) {
    if cfg!(windows) {
        let mut cmd = Command::new("taskkill");
        cmd.args(["/T", "/F", "/PID", &child.id().to_string()]);
        cmd.stdin(Stdio::null());
        no_window(&mut cmd);
        let _ = cmd.stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    let _ = child.kill();
}

/// Keeps Windows from opening a console window for a console tool when
/// we have no console, as the desktop app. With one the tool shares it,
/// so Ctrl+C still ends both.
#[cfg_attr(not(windows), allow(unused_variables))]
pub(crate) fn no_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut console = std::fs::OpenOptions::new();
        if console.write(true).open("CONOUT$").is_err() {
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
    }
}
