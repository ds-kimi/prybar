use prybar_tools::compile::{compile_command, parse_log};
use prybar_tools::process::run;
use prybar_tools::runner::Runner;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Some shipped collision meshes make studiomdl spin for many minutes;
/// a sample run must finish, so those count as compile failures.
const TIMEOUT: Duration = Duration::from_secs(120);

/// studiomdl with a deadline; `Err` holds the reason for the report.
pub fn compile(studiomdl: &Path, game: &Path, qc: &Path) -> Result<(), String> {
    let mut cmd = compile_command(&Runner::for_host(), studiomdl, game, qc);
    let never = AtomicBool::new(false);
    let (ok, log) =
        run(&mut cmd, &game.join("studiomdl.log"), TIMEOUT, &never).map_err(|e| e.to_string())?;
    verdict(ok, &log)
}

fn verdict(exited_ok: bool, log: &[u8]) -> Result<(), String> {
    let (errors, _) = parse_log(&String::from_utf8_lossy(log));
    if exited_ok && errors.is_empty() {
        return Ok(());
    }
    let why: Vec<&str> = errors.iter().map(|l| l.text.as_str()).collect();
    Err(if why.is_empty() {
        "studiomdl failed".to_owned()
    } else {
        why.join(" | ")
    })
}
