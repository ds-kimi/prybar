//! A model made or edited in another tool, on its way to a Source model:
//! a glTF or a `.blend` becomes a studiomdl project (QC, SMD, VTA, VMT,
//! VTF), and with `compile` an MDL in the game. `prybar-import` reads the
//! file; what touches the disk or runs a tool is here.

mod compile;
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
pub use files::Folder;
pub use marks::Marks;
pub use materials::{
    write_materials, MaterialsReport, Status, Target, WrittenMaterial, WrittenTexture,
};
pub use options::{ImportOptions, ImportReport, ImportedModel};
pub use prybar_import::{Up, Usage};

use crate::Result;
use env::Env;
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
    let one = |job: &jobs::Job| one::run(job, &env, opts, progress);
    let results: Vec<_> = jobs.par_iter().map(one).collect();
    for result in results {
        match result {
            Ok(model) => report.models.push(model),
            Err(failure) => report.failures.push(failure),
        }
    }
    options::same_name(&mut report);
    if let Some(game) = opts.game.as_deref().filter(|_| opts.compile) {
        compile::all(game, opts, &mut report.models, progress)?;
    }
    Ok(report)
}
