use super::{needs, uncopied, Compiled};
use crate::import::ImportedModel;
use crate::model::include_path;
use crate::texture::{file_in, normalize};
use crate::tools::{CompileItem, ItemStatus};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub type Found = Vec<(PathBuf, Option<SystemTime>)>;

/// Where the compiled `model` is in the game, and when it was written.
/// studiomdl puts `models/` before the name, one that has it already
/// included; the engine's own path is the other place it could be.
pub fn found(model: &ImportedModel, game_dir: &Path) -> Found {
    let engine = include_path(&model.modelname);
    let name = normalize(&model.modelname);
    let paths = [
        format!("models/{}.mdl", name.trim_end_matches(".mdl")),
        engine,
    ];
    let files = paths.iter().filter_map(|p| file_in(game_dir, p));
    let time = |f: &PathBuf| std::fs::metadata(f).and_then(|m| m.modified()).ok();
    files.map(|f| (f.clone(), time(&f))).collect()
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
    let mdl = written(&item, found(model, game_dir), &before).filter(|_| ok);
    if mdl.is_none() && ok {
        // It exits with 0 after some errors it does not name as such.
        (item.status, item.code) = (ItemStatus::Failed, crate::ExitCode::Tool as u8);
        let path = include_path(&model.modelname);
        item.error = Some(format!(
            "studiomdl wrote no {path} in {}",
            game_dir.display()
        ));
    }
    if mdl.is_some() {
        uncopied(model, game_dir);
    }
    let missing = mdl.as_ref().map(|mdl| needs(mdl, model, game_dir));
    Compiled {
        item,
        log,
        missing: missing.unwrap_or_default(),
        mdl,
    }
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

/// The one of `now` this compile wrote. Some file systems count time in
/// seconds, so what studiomdl says counts too.
fn written(item: &CompileItem, now: Found, before: &Found) -> Option<PathBuf> {
    let said = item.outputs.iter();
    let said = said.map(|o| o.to_lowercase()).any(|o| o.ends_with(".mdl"));
    let new = now.iter().position(|n| !before.contains(n));
    let at = new.or(said.then_some(0))?;
    now.into_iter().nth(at).map(|n| n.0)
}
