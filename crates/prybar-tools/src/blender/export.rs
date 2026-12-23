use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use serde::Deserialize;

use crate::{process, ToolError};

/// Run inside Blender once the file is open.
const SCRIPT: &str = include_str!("export.py");

/// Heavy modifiers and hundreds of actions take minutes.
const LIMIT: Duration = Duration::from_secs(1200);

/// What a `.blend` became.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Exported {
    #[serde(skip)]
    pub glb: Vec<u8>,
    /// Frames per second of the scene.
    pub fps: Option<f32>,
    /// What the user should know about the export.
    #[serde(default)]
    pub notes: Vec<String>,
}

/// Has `blender` export `blend` with the settings the import expects. The
/// file is not changed, and Python stored in it does not run.
pub fn export_glb(
    blender: &Path,
    blend: &Path,
    cancel: &AtomicBool,
) -> Result<Exported, ToolError> {
    // Absolute: the working folder changes, and no name reads as an option.
    let blend = std::path::absolute(blend).map_err(|e| ToolError::io(blend, e))?;
    let dir = tempfile::tempdir().map_err(|e| ToolError::io(&std::env::temp_dir(), e))?;
    let glb = dir.path().join("model.glb");
    let mut cmd = Command::new(blender);
    // Blender obeys its options in order: scripts are off before it opens
    // the file, and errors count before ours runs.
    cmd.args(["-b", "--factory-startup", "--disable-autoexec"])
        .arg(&blend)
        .args(["--python-exit-code", "3", "--python-expr", SCRIPT, "--"])
        .arg(&glb)
        .current_dir(dir.path());
    let (ok, log) = process::run(&mut cmd, &dir.path().join("log"), LIMIT, cancel)?;
    let log = String::from_utf8_lossy(&log);
    let said = log
        .lines()
        .rev()
        .find_map(|l| l.strip_prefix("PRYBAR_JSON "));
    let done = said
        .filter(|_| ok)
        .and_then(|s| serde_json::from_str(s).ok());
    let mut done: Exported = done.ok_or_else(|| ToolError::Blender(why(&log)))?;
    done.glb = std::fs::read(&glb).map_err(|e| ToolError::io(&glb, e))?;
    Ok(done)
}

/// The last error in Blender's output.
fn why(log: &str) -> String {
    let error = |l: &&str| l.contains("Error: ") || l.contains("ERROR ");
    let line = log.lines().rev().find(error);
    let line = line.unwrap_or("it gave no reason").trim();
    // Its own reports start with a time and a category.
    let text = line.rsplit_once("| ERROR ").map_or(line, |(_, text)| text);
    text.trim().to_owned()
}
