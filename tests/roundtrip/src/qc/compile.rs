use super::{StageErr, Tools};
use prybar_mdl::ModelIr;
use prybar_service::model::load;
use prybar_service::source::Origin;
use std::path::Path;

/// Compiles `qc` into `game`, a game of its own made there, and reads the
/// model called `name` back.
pub fn compile(qc: &Path, name: &str, game: &Path, tools: &Tools) -> Result<ModelIr, StageErr> {
    std::fs::create_dir_all(game).map_err(|e| ("io", e.to_string()))?;
    std::fs::copy(tools.gameinfo, game.join("gameinfo.txt")).map_err(|e| ("io", e.to_string()))?;
    crate::process::compile(tools.studiomdl, game, qc).map_err(|e| ("compile", e))?;
    let name = name.replace('\\', "/");
    let stem = game.join("models").join(name.trim_end_matches(".mdl"));
    let stem = stem.to_string_lossy().into_owned();
    load(Origin::Disk, &stem).map_err(|e| ("reparse", e.to_string()))
}
