use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use super::clip::{bounded, why};
use super::{Ask, Made, Provider};
use crate::{process, ToolError};

/// A clip of ten seconds takes a few; an old machine may need many more.
const LIMIT: Duration = Duration::from_secs(300);

/// SprongMotion through the helper: `program` with `model`. The prompt goes
/// in a file, so no shell and no list of processes sees it.
#[derive(Debug, Clone)]
pub struct Local {
    pub program: PathBuf,
    pub model: PathBuf,
}

impl Provider for Local {
    fn make(&self, ask: &Ask, _: &dyn Fn(&str)) -> Result<Made, ToolError> {
        run(&self.program, &self.model, ask)
    }
}

fn run(program: &Path, model: &Path, ask: &Ask) -> Result<Made, ToolError> {
    let dir = tempfile::tempdir().map_err(|e| ToolError::io(&std::env::temp_dir(), e))?;
    let write = |name: &str, text: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, text).map_err(|e| ToolError::io(&path, e))
    };
    write("prompt.txt", ask.prompt)?;
    let mut cmd = Command::new(program);
    cmd.arg(model).args(["prompt.txt", "out.bvh"]);
    cmd.args([ask.seconds.to_string(), ask.seed.to_string()]);
    if !ask.path.is_empty() {
        let line = |p: &[f64; 2]| format!("{} {}\n", p[0], p[1]);
        write("path.txt", &ask.path.iter().map(line).collect::<String>())?;
        cmd.arg("path.txt");
    }
    cmd.current_dir(dir.path());
    let (ok, log) = process::run(
        &mut cmd,
        &dir.path().join("log"),
        LIMIT,
        &AtomicBool::new(false),
    )?;
    let mut made = told(ok, &String::from_utf8_lossy(&log))?;
    made.bvh = bounded(&dir.path().join("out.bvh"))?;
    Ok(made)
}

/// Its answer is the last line that is JSON.
fn told(ok: bool, log: &str) -> Result<Made, ToolError> {
    let line = log.lines().rev().find(|l| l.starts_with('{'));
    let made = line.filter(|_| ok).map(serde_json::from_str);
    let made = made.and_then(|m| m.ok());
    made.ok_or_else(|| ToolError::Motion(why(log)))
}
