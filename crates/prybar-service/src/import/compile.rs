use super::{ImportOptions, ImportReport, ImportedModel};
use crate::deps::{deps, DepsOptions};
use crate::model::include_path;
use crate::texture::file_in;
use crate::tools::{self, CompileItem, CompileOptions, ItemStatus};
use crate::{Result, ServiceError};
use serde::Serialize;
use std::collections::HashMap;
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

/// Compiles the QC of every model into `game`.
pub fn all(
    game: &str,
    opts: &ImportOptions,
    models: &mut [ImportedModel],
    progress: &(dyn Fn(&str) + Sync),
) -> Result<()> {
    let name = |m: &ImportedModel| m.qc.display().to_string();
    let qcs: Vec<String> = models.iter().map(name).collect();
    let never = AtomicBool::new(false);
    let cancel = opts.cancel.as_deref().unwrap_or(&never);
    let done = tools::compile_batch(game, &qcs, &CompileOptions::default(), progress, cancel)?;
    let mut done: HashMap<_, _> = done.items.into_iter().map(|i| (i.qc.clone(), i)).collect();
    let game_dir = tools::game(game)?.game_dir;
    for model in models {
        if let Some(item) = done.remove(&name(model)) {
            model.compile = Some(one(item, model, &game_dir)?);
        }
    }
    Ok(())
}

fn one(mut item: CompileItem, model: &ImportedModel, game_dir: &Path) -> Result<Compiled> {
    let mut log = None;
    if !item.log.is_empty() {
        let file = model.out_dir.join("compile.log");
        std::fs::write(&file, &item.log).map_err(|e| ServiceError::io(&file, e))?;
        log = Some(file);
    }
    let path = include_path(&model.modelname);
    let mdl = file_in(game_dir, &path).filter(|_| item.status == ItemStatus::Ok);
    if mdl.is_none() && item.status == ItemStatus::Ok {
        // It exits with 0 after some errors it does not name as such.
        item.status = ItemStatus::Failed;
        item.code = crate::ExitCode::Tool as u8;
        let where_to = game_dir.display();
        item.error = Some(format!("studiomdl wrote no {path} in {where_to}"));
    }
    let missing = match &mdl {
        Some(mdl) => missing(mdl, model, game_dir)?,
        None => Vec::new(),
    };
    Ok(Compiled {
        item,
        mdl,
        log,
        missing,
    })
}

/// The project's materials count as there: they are not in the game yet.
fn missing(mdl: &Path, model: &ImportedModel, game_dir: &Path) -> Result<Vec<String>> {
    let opts = DepsOptions {
        recursive: false,
        game_dirs: Some(vec![game_dir.to_path_buf()]),
        with: Some(model.out_dir.clone()),
    };
    Ok(deps(&[mdl.display().to_string()], &opts)?.missing)
}

/// Warns of models that would compile over each other.
pub fn same_name(report: &mut ImportReport) {
    let mut first: HashMap<String, &str> = HashMap::new();
    for model in &report.models {
        let path = include_path(&model.modelname);
        if let Some(other) = first.get(&path) {
            let who = format!("{other} and {}", model.input);
            let w = format!("{who} are both {path}: in the game the last one compiled wins");
            report.warnings.push(w);
            continue;
        }
        first.insert(path, &model.input);
    }
}
