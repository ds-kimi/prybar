use prybar_tools::process;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

/// Blender needs minutes for hundreds of actions (`--includes`).
const TIMEOUT: Duration = Duration::from_secs(1200);

/// Sends `input` through Blender's importer and exporter into `output`.
pub fn roundtrip(input: &Path, output: &Path, extra: &[&str]) -> Result<(), String> {
    let mut cmd = script("blender_roundtrip.py")?;
    cmd.arg(input).arg(output).args(extra);
    run(&mut cmd, &output.with_extension("log"))
}

/// The bind pose drawn by Blender; `None` when no mesh is visible.
pub fn render(input: &Path, png: &Path) -> Result<Option<Vec<u8>>, String> {
    let png = std::path::absolute(png).map_err(|e| e.to_string())?;
    // A picture left by an earlier run must not pass for this one.
    let _ = std::fs::remove_file(&png);
    let mut cmd = script("blender_inspect.py")?;
    cmd.arg(input).arg(&png).arg("rest");
    run(&mut cmd, &png.with_extension("png.log"))?;
    Ok(std::fs::read(&png).ok())
}

/// The Blender the import would use, on one of our scripts.
fn script(name: &str) -> Result<Command, String> {
    let blender = prybar_tools::blender::find().map_err(|e| e.to_string())?;
    let scripts: PathBuf = [env!("CARGO_MANIFEST_DIR"), "../../scripts/verify", name]
        .iter()
        .collect();
    let mut cmd = Command::new(blender);
    cmd.args(["-b", "--factory-startup", "--python-exit-code", "3"]);
    cmd.arg("--python").arg(scripts).arg("--");
    Ok(cmd)
}

fn run(cmd: &mut Command, log: &Path) -> Result<(), String> {
    let (ok, _) = process::run(cmd, log, TIMEOUT, &AtomicBool::new(false))
        .map_err(|e| format!("blender: {e}"))?;
    ok.then_some(())
        .ok_or_else(|| format!("blender failed, see {}", log.display()))
}
