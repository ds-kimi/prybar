//! A model made or edited in another tool, on its way to a Source model:
//! a glTF or a `.blend` becomes a studiomdl project (QC, SMD, VTA, VMT,
//! VTF), and with `compile` an MDL in the game. `prybar-import` reads the
//! file; what touches the disk or runs a tool is here.

mod compile;
mod deliver;
mod env;
mod files;
mod jobs;
mod marks;
mod materials;
mod one;
mod options;
mod project;
mod told;

pub use compile::Compiled;
pub(crate) use deliver::{compile as compile_one, deliver};
pub use files::Folder;
pub use jobs::{named as inputs, readable};
pub use marks::Marks;
pub use materials::{
    write_materials, MaterialsReport, Status, Target, WrittenMaterial, WrittenTexture,
};
pub use options::{ImportOptions, ImportReport, ImportedModel};
pub use prybar_import::{Up, Usage};

use crate::model::Failure;
use crate::Result;
use env::Env;
use jobs::Job;
use rayon::prelude::*;

/// Imports every `.glb`, `.gltf` and `.blend` the arguments name (files,
/// folders, wildcards), each into a project folder of its own under
/// `opts.out`. A bad file lands in `failures` and never stops the batch;
/// options that cannot work fail the call before anything is written. A
/// failed compile is no failure of the import: see
/// [`ImportedModel::compile`].
pub fn import(
    args: &[String],
    opts: &ImportOptions,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<ImportReport> {
    let mut report = ImportReport::default();
    let jobs = jobs::jobs(args, opts, &mut report)?;
    let env = Env::new(opts, jobs.len())?;
    for result in run(&jobs, &|job| one::run(job, &env, opts, progress)) {
        match result {
            Ok(model) => report.models.push(model),
            Err(failure) => report.failures.push(failure),
        }
    }
    options::same_name(&mut report);
    if let Some(game) = opts.game.as_deref().filter(|_| opts.compile) {
        compile::all(game, opts, &mut report.models, progress);
    }
    Ok(report)
}

type Outcome = std::result::Result<ImportedModel, Failure>;

/// Every job, in the order they came. Those that need Blender go one by
/// one, each takes a lot of memory, and hold up no more than one thread.
fn run(jobs: &[Job], one: &(dyn Fn(&Job) -> Outcome + Sync)) -> Vec<Outcome> {
    let all = jobs.iter().enumerate();
    let (blends, plain): (Vec<_>, Vec<_>) = all.partition(|j| one::is_blend(&j.1.file));
    let (mut done, blends) = rayon::join(
        || -> Vec<_> { plain.par_iter().map(|j| (j.0, one(j.1))).collect() },
        || -> Vec<_> { blends.iter().map(|j| (j.0, one(j.1))).collect() },
    );
    done.extend(blends);
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}
