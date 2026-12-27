//! A batch file stands in for studiomdl, so no game install is needed.
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use prybar_tools::compile::{compile_streamed, CompileReport};
use prybar_tools::runner::Runner;

/// Runs `body` as `studiomdl.cmd` in `dir`, stopped at its first line
/// when `cancel` is set.
fn run(dir: &Path, body: &str, cancel: bool) -> CompileReport {
    let tool: PathBuf = dir.join("studiomdl.cmd");
    std::fs::write(&tool, body).unwrap();
    let qc = dir.join("a.qc");
    std::fs::write(&qc, "$modelname x.mdl\n").unwrap();
    let stop = AtomicBool::new(false);
    let on_line = &mut |_: &str| stop.store(cancel, Ordering::Relaxed);
    compile_streamed(&Runner::Native, (&tool, dir, &qc), on_line, &stop).unwrap()
}

/// Cancel ends what the tool started too, and does not wait for it.
#[test]
fn cancel_leaves_no_child_running() {
    let tmp = tempfile::tempdir().unwrap();
    // `&&`: a ping that was killed must not count as one that ended.
    let body = "@cmd /c \"echo started & ping -n 6 127.0.0.1 >nul && echo late >late.txt\"\r\n";
    let start = Instant::now();
    let report = run(tmp.path(), body, true);
    assert!(!report.success);
    assert!(start.elapsed() < Duration::from_secs(4), "waited for ping");
    std::thread::sleep(Duration::from_secs(8));
    assert!(!tmp.path().join("late.txt").exists(), "ping went on");
}

/// The files written come from every line, also those past the end of
/// the kept log.
#[test]
fn outputs_past_the_kept_log_are_reported() {
    let tmp = tempfile::tempdir().unwrap();
    let line = format!("{}\r\n", "x".repeat(99));
    std::fs::write(tmp.path().join("long.txt"), line.repeat(45_000)).unwrap();
    let body = "@type long.txt\r\n@echo writing C:/g/models/x.mdl:\r\n";
    let report = run(tmp.path(), body, false);
    assert!(report.success);
    assert_eq!(report.outputs, ["C:/g/models/x.mdl"]);
}
