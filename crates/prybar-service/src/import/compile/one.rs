use super::Compiled;
use crate::deps::{deps, DepsOptions};
use crate::import::ImportedModel;
use crate::model::include_path;
use crate::texture::file_in;
use crate::tools::{CompileItem, ItemStatus};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub type Found = Option<(PathBuf, Option<SystemTime>)>;

/// The compiled `model` in the game, and when it was written.
pub fn found(model: &ImportedModel, game_dir: &Path) -> Found {
    let mdl = file_in(game_dir, &include_path(&model.modelname))?;
    let time = std::fs::metadata(&mdl).and_then(|m| m.modified()).ok();
    Some((mdl, time))
}

/// What does not work here is told on the model: it is written, and so
/// are the others.
pub fn one(
    mut item: CompileItem,
    model: &mut ImportedModel,
    game_dir: &Path,
    before: Found,
) -> Compiled {
    let log = log(&item.log, model);
    let ok = item.status == ItemStatus::Ok;
    let mdl = found(model, game_dir).filter(|now| ok && before.as_ref() != Some(now));
    if mdl.is_none() && ok {
        // It exits with 0 after some errors it does not name as such.
        (item.status, item.code) = (ItemStatus::Failed, crate::ExitCode::Tool as u8);
        let path = include_path(&model.modelname);
        item.error = Some(format!(
            "studiomdl wrote no {path} in {}",
            game_dir.display()
        ));
    }
    let mdl = mdl.map(|m| m.0);
    let missing = mdl.as_ref().map(|mdl| needs(mdl, model, game_dir));
    Compiled {
        item,
        log,
        missing: missing.unwrap_or_default(),
        mdl,
    }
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

/// Keeps what studiomdl printed next to the QC.
fn log(text: &str, model: &mut ImportedModel) -> Option<PathBuf> {
    if text.is_empty() {
        return None;
    }
    let file = model.out_dir.join("compile.log");
    match std::fs::write(&file, text) {
        Ok(()) => Some(file),
        Err(e) => {
            model.warnings.push(format!("{}: {e}", file.display()));
            None
        }
    }
}
