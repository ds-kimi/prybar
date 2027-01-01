//! Where compiled models go. studiomdl only writes into a game folder, so
//! for any other place it gets a game folder of its own, and the files are
//! copied from there: a model of that name in the real game stays as it is.

use super::super::tool_error;
use crate::{Result, ServiceError};
use prybar_tools::compile::{compile_streamed, CompileReport, LogLine};
use prybar_tools::runner::Runner;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// The folder [`Destination::BesideQc`] makes next to each QC.
pub const BESIDE: &str = "compiled";

/// Where the compiled files of a QC go. Outside the game they keep their
/// `models/...` path, so the folder can be used as an addon.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Destination {
    #[default]
    Game,
    /// A `compiled` folder next to the QC.
    BesideQc,
    Folder(PathBuf),
}

impl Destination {
    /// The folder for `qc`; `None` is the game's own.
    fn folder(&self, qc: &Path) -> Option<PathBuf> {
        let dir = match self {
            Self::Game => return None,
            Self::BesideQc => qc.parent().unwrap_or(Path::new("")).join(BESIDE),
            Self::Folder(dir) => dir.clone(),
        };
        Some(std::path::absolute(&dir).unwrap_or(dir))
    }
}

/// Runs studiomdl on `qc` and leaves what it made in `to`. A compile that
/// failed or was cancelled leaves nothing outside the game.
pub fn run(
    (studiomdl, game_dir, qc): (&Path, &Path, &Path),
    to: &Destination,
    on_line: &mut dyn FnMut(&str),
    cancel: &AtomicBool,
) -> Result<CompileReport> {
    let mut build = |game: &Path| {
        let paths = (studiomdl, game, qc);
        compile_streamed(&Runner::for_host(), paths, on_line, cancel).map_err(tool_error)
    };
    let Some(out) = to.folder(qc) else {
        return build(game_dir);
    };
    let scratch = tempfile::tempdir().map_err(|e| ServiceError::io(&std::env::temp_dir(), e))?;
    let info = game_dir.join("gameinfo.txt");
    std::fs::copy(&info, scratch.path().join("gameinfo.txt"))
        .map_err(|e| ServiceError::io(&info, e))?;
    placed(build(scratch.path())?, scratch.path(), &out)
}

/// `report` with its files copied from `scratch` to `out`. studiomdl ends
/// well after some errors it does not name, so no file is a failure.
fn placed(mut report: CompileReport, scratch: &Path, out: &Path) -> Result<CompileReport> {
    report.outputs.clear();
    if !report.success {
        return Ok(report);
    }
    report.outputs = deliver(scratch, out)?;
    if report.outputs.is_empty() {
        report.success = false;
        report.errors.push(LogLine {
            line: report.log.lines().count(),
            text: "studiomdl wrote no model".into(),
        });
    }
    Ok(report)
}

/// Copies the `models` tree of `scratch` into `out`. The disk is asked,
/// not the log, which does not name every file.
fn deliver(scratch: &Path, out: &Path) -> Result<Vec<String>> {
    let mut made = Vec::new();
    let tree = walkdir::WalkDir::new(scratch.join("models")).sort_by_file_name();
    for file in tree
        .into_iter()
        .flatten()
        .filter(|e| e.file_type().is_file())
    {
        let inner = file.path().strip_prefix(scratch).unwrap_or(file.path());
        let target = out.join(inner);
        let dir = target.parent().unwrap_or(out);
        std::fs::create_dir_all(dir).map_err(|e| ServiceError::io(dir, e))?;
        std::fs::copy(file.path(), &target).map_err(|e| ServiceError::io(&target, e))?;
        made.push(target.display().to_string());
    }
    Ok(made)
}
