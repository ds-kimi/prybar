mod one;

use super::{ImportOptions, ImportedModel};
use crate::model::include_path;
use crate::tools::{self, CompileItem, CompileOptions};
use crate::Result;
use one::{found, one};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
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

/// Compiles the QC of every model into `game`. Models of one name take
/// turns: at once, their files would mix.
pub fn all(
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
