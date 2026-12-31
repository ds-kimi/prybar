use std::io::Read;
use std::path::Path;

use crate::ToolError;

/// A clip of ten seconds is about 120 KB.
const MAX_CLIP: u64 = 16 << 20;

/// The file the helper wrote.
pub fn bounded(path: &Path) -> Result<Vec<u8>, ToolError> {
    let fail = |e| ToolError::io(path, e);
    let mut out = Vec::new();
    let file = std::fs::File::open(path).map_err(fail)?;
    let mut some = file.take(MAX_CLIP + 1);
    some.read_to_end(&mut out).map_err(fail)?;
    match out.len() as u64 > MAX_CLIP {
        true => Err(ToolError::Motion("the clip is too long".into())),
        false => Ok(out),
    }
}

/// The last thing a program said.
pub fn why(log: &str) -> String {
    let line = log.lines().rev().find(|l| !l.trim().is_empty());
    let line = line.unwrap_or("it gave no reason").trim();
    let line = line.strip_prefix("prybar-motion: ").unwrap_or(line);
    line.chars().take(300).collect()
}
