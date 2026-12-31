use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use serde::Deserialize;

use super::clip::bounded;
use crate::{process, ToolError};

/// A clip of ten seconds takes a few; an old machine may need many more.
const LIMIT: Duration = Duration::from_secs(300);

/// One clip to make.
#[derive(Debug, Clone, Default)]
pub struct Ask<'a> {
    pub prompt: &'a str,
    pub seconds: f64,
    pub seed: u32,
    /// Places to pass, metres to the left and forward; none is free.
    pub path: &'a [[f64; 2]],
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Made {
    /// A BVH file, not looked at yet.
    #[serde(skip)]
    pub bvh: Vec<u8>,
    /// Name and hash: the same one gives the same clip for the same seed.
    pub model: String,
    /// Words of the prompt the model does not know.
    #[serde(default)]
    pub unknown_words: Vec<String>,
}

/// Runs the helper `program` with `model`. The prompt goes in a file, so no
/// shell and no list of processes sees it.
pub fn run(
    program: &Path,
    model: &Path,
    ask: &Ask,
    cancel: &AtomicBool,
) -> Result<Made, ToolError> {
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
    let (ok, log) = process::run(&mut cmd, &dir.path().join("log"), LIMIT, cancel)?;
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

/// The last thing the helper said.
fn why(log: &str) -> String {
    let line = log.lines().rev().find(|l| !l.trim().is_empty());
    let line = line.unwrap_or("it gave no reason").trim();
    let line = line.strip_prefix("prybar-motion: ").unwrap_or(line);
    line.chars().take(300).collect()
}
