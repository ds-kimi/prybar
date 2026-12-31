//! Models to glTF: the same inputs and output tree as decompile, one
//! `.glb` (or `.gltf` + `.bin`) per model.

mod jobs;
mod one;
mod save;

pub(super) use save::write as write_gltf;

use super::batch::{failure, Placed};
use super::Failure;
use crate::source::{expand, Batch, Origin};
use crate::Result;
use jobs::Job;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    /// One binary file, textures embedded.
    #[default]
    Glb,
    /// JSON text plus a `.bin` next to it.
    Gltf,
}

#[derive(Debug, Clone, Default)]
pub struct ExportOptions {
    /// Models land in `<out>/<path relative to the input root>/`.
    pub out: PathBuf,
    pub recursive: bool,
    /// `<out>/<model name>/` for every model instead of the mirrored tree.
    pub flat: bool,
    pub format: ExportFormat,
    pub gltf: prybar_gltf::Options,
    /// Leave out the sequences of `$includemodel` files (`--no-includes`);
    /// by default they are merged in, bones matched by name.
    pub no_includes: bool,
    /// Folder searched before the model's tree and the games (`--with`),
    /// so built textures are embedded before they are packed.
    pub with: Option<PathBuf>,
    /// Set by a GUI cancel: models not started yet fail as "cancelled".
    pub cancel: Option<Arc<AtomicBool>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExportedModel {
    pub input: String,
    /// The `.glb` or `.gltf` written.
    pub file: PathBuf,
    /// Size of everything written for this model.
    pub bytes: u64,
    /// `$includemodel` files whose sequences were added as animations.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub included: Vec<crate::model::IncludedFile>,
    /// What was left out or drawn with a stand-in; the file is usable.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ExportReport {
    pub models: Vec<ExportedModel>,
    pub failures: Vec<Failure>,
    /// Renamed output folders and models named twice.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

/// Exports every model the arguments name, in parallel. A bad model or
/// an argument that names nothing lands in `failures` and never stops
/// the batch. `$includemodel` files are not exported on their own: their
/// sequences become animations of the model that names them.
pub fn export(
    args: &[String],
    opts: &ExportOptions,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<ExportReport> {
    crate::texture::Sources::check_override(opts.with.as_deref())?;
    // Opened once: every model of the batch searches the same game VPKs.
    let games = crate::texture::Sources::games(&games());
    let mut report = ExportReport::default();
    let mut run = (Placed::default(), HashSet::new());
    for arg in args {
        match expand(arg, opts.recursive) {
            Ok(b) => batch(&b, opts, (&games, progress), &mut run, &mut report),
            Err(e) if e.exit_code() == crate::ExitCode::Usage => return Err(e),
            Err(e) => report.failures.push(failure(arg, &e)),
        }
    }
    report.warnings.extend(run.0.warnings);
    Ok(report)
}

type Env<'a> = (&'a crate::texture::Sources, &'a (dyn Fn(&str) + Sync));
type Run = (Placed, HashSet<String>);

fn batch(
    batch: &Batch,
    opts: &ExportOptions,
    (games, progress): Env,
    (placed, done): &mut Run,
    report: &mut ExportReport,
) {
    let origin = batch.package.as_ref().map_or(Origin::Disk, Origin::Package);
    let jobs = jobs::jobs(batch, opts, placed, done, report);
    let shared = one::shared(batch, games);
    let results: Vec<_> = jobs
        .par_iter()
        .map(|j: &Job| one::run(origin, &shared, j, opts, progress))
        .collect();
    for r in results {
        match r {
            Ok(m) => report.models.push(m),
            Err(f) => report.failures.push(f),
        }
    }
}

/// Game folders from the user's config, searched for materials after
/// the model's own tree.
fn games() -> Vec<PathBuf> {
    crate::tools::config_get()
        .map(|c| c.games.into_iter().map(|g| g.game_dir).collect())
        .unwrap_or_default()
}
