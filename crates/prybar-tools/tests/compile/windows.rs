//! A batch file stands in for studiomdl, so no game install is needed.
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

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

/// studiomdl does not say that it wrote the collision; one of an earlier
/// compile is not its work.
#[test]
fn collision_of_this_compile_is_an_output() {
    let tmp = tempfile::tempdir().unwrap();
    let old = std::fs::File::create(tmp.path().join("old.phy")).unwrap();
    let hour = Duration::from_secs(3600);
    old.set_modified(SystemTime::now() - hour).unwrap();
    let body =
        "@echo x>new.phy\r\n@echo writing %cd%\\new.mdl:\r\n@echo writing %cd%\\old.mdl:\r\n";
    let report = run(tmp.path(), body, false);
    let phy = report.outputs.iter().filter(|o| o.ends_with(".phy"));
    let names: Vec<_> = phy.map(|p| Path::new(p).file_name().unwrap()).collect();
    assert_eq!(names, ["new.phy"], "{}", report.log);
}
