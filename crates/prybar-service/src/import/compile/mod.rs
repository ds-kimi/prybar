mod one;

use super::{ImportOptions, ImportedModel, Status, WrittenMaterial};
use crate::deps::{deps, DepsOptions};
use crate::model::include_path;
use crate::tools::{self, CompileItem, CompileOptions, ItemStatus};
use crate::Result;
use one::{found, one};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

/// What studiomdl made of an imported project.
#[derive(Debug, Clone, Serialize)]
pub struct Compiled {
    #[serde(flatten)]
    pub item: CompileItem,
    /// The model in the game folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mdl: Option<PathBuf>,
    /// Everything studiomdl printed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log: Option<PathBuf>,
    /// Files the model needs that are neither in the game nor in the
    /// project.
    pub missing: Vec<String>,
}

/// Compiles the QC of every model into `game`. The projects are written
/// by now, so what stops the compiles as a whole is told on each model
/// that had none, never in place of the report.
pub fn all(
    game: &str,
    opts: &ImportOptions,
    models: &mut [ImportedModel],
    progress: &(dyn Fn(&str) + Sync),
) {
    let Err(e) = turns(game, opts, models, progress) else {
        return;
    };
    for model in models.iter_mut().filter(|m| m.compile.is_none()) {
        let qc = model.qc.display().to_string();
        let (code, why) = (e.exit_code() as u8, e.to_string());
        model.compile = Some(Compiled {
            item: CompileItem::without_run(qc, ItemStatus::Failed, code, why),
            mdl: None,
            log: None,
            missing: Vec::new(),
        });
    }
}

/// Models of one name take turns: at once, their files would mix.
fn turns(
    game: &str,
    opts: &ImportOptions,
    models: &mut [ImportedModel],
    progress: &(dyn Fn(&str) + Sync),
) -> Result<()> {
    let never = AtomicBool::new(false);
    let cancel = opts.cancel.as_deref().unwrap_or(&never);
    let game_dir = tools::game(game)?.game_dir;
    let mut left: Vec<&mut ImportedModel> = models.iter_mut().collect();
    while !left.is_empty() {
        let mut names = HashSet::new();
        let first = |m: &&mut ImportedModel| names.insert(include_path(&m.modelname));
        let (turn, later): (Vec<_>, Vec<_>) = left.into_iter().partition(first);
        left = later;
        let qcs: Vec<String> = turn.iter().map(|m| m.qc.display().to_string()).collect();
        let before: Vec<_> = turn.iter().map(|m| found(m, &game_dir)).collect();
        let options = CompileOptions::default();
        let done = tools::compile_batch(game, &qcs, &options, progress, cancel)?.items;
        let mut done: HashMap<_, _> = done.into_iter().map(|i| (i.qc.clone(), i)).collect();
        for ((model, qc), before) in turn.into_iter().zip(&qcs).zip(before) {
            if let Some(item) = done.remove(qc) {
                model.compile = Some(one(item, model, &game_dir, before));
            }
        }
    }
    Ok(())
}

/// The files `mdl` needs and nobody has. The project's materials count as
/// there: they are not in the game yet.
fn needs(mdl: &Path, model: &mut ImportedModel, game_dir: &Path) -> Vec<String> {
    let opts = DepsOptions {
        recursive: false,
        game_dirs: Some(vec![game_dir.to_path_buf()]),
        with: Some(model.out_dir.clone()),
    };
    let found = deps(&[mdl.display().to_string()], &opts);
    let failed = |e| model.warnings.push(format!("{}: {e}", mdl.display()));
    found.map_err(failed).map(|d| d.missing).unwrap_or_default()
}

/// Nothing is written into the game but by studiomdl, so new materials
/// wait in the project; without a word the model would be a checker.
fn uncopied(model: &mut ImportedModel, game_dir: &Path) {
    let project = model.out_dir.display().to_string();
    // One kept in the project is one people edited there.
    let here =
        |m: &WrittenMaterial| m.status == Status::Written || m.location.as_ref() == Some(&project);
    if model.materials.iter().any(here) {
        model.warnings.push(format!(
            "Materials written or edited in the project are not in the game yet: copy {} into {}",
            model.out_dir.join("materials").display(),
            game_dir.display()
        ));
    }
}
