//! Every file a model needs in game, and where each one was found.
//!
//! The walk follows what the engine loads: the model and its companions,
//! each material under every `$cdmaterials` folder, the VMT include chain
//! and every texture parameter, `$includemodel`s (recursively), and the
//! sounds its animation events play. Lookups go through the same
//! `texture::Sources` as previews and exports, so a file the preview
//! finds is a file this list reports.

mod bundle;
mod companion;
mod material;
mod model;
pub(crate) mod params;
mod sound;
mod stage;
#[cfg(test)]
mod tests;
mod walk;

pub use bundle::{bundle, BundleFormat, BundleReport, BundleRequest, Skipped};

use crate::texture::{tree_root, Sources};
use crate::Result;
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walk::Walk;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Model,
    /// `.vvd`, `.vtx`, `.phy`, `.ani` next to a model.
    Companion,
    IncludedModel,
    Material,
    Texture,
    Sound,
    /// A sound script entry (`Weapon_Pistol.Single`): resolved by the
    /// game's sound scripts, which this list does not read.
    SoundScript,
}

/// Where a dependency was found; `missing` when no root holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DepOrigin {
    /// The model's own folder tree on disk.
    Loose,
    /// The package the model was read from.
    Package,
    GameFolder,
    GameVpk,
    /// The override folder (`--with`), searched before everything else.
    Override,
    Missing,
    /// Not a file: a sound script name.
    NotAFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dep {
    pub kind: Kind,
    /// Game path (`materials/models/props/crate.vmt`), lowercase.
    pub path: String,
    pub origin: DepOrigin,
    /// The folder or package it was found in.
    pub found_in: Option<String>,
    /// Game paths of the files that need it, in the order met.
    pub required_by: Vec<String>,
    /// Paths looked for when the file is missing under several names.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tried: Vec<String>,
    /// The file on disk, or the package holding it; read by `bundle`.
    #[serde(skip)]
    pub file: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DepFailure {
    /// The model, or the input argument when it named no readable model.
    pub input: String,
    pub error: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DepsReport {
    /// Game paths of the models asked for.
    pub models: Vec<String>,
    pub files: Vec<Dep>,
    /// Game paths of the files no root holds.
    pub missing: Vec<String>,
    /// Every folder and package searched, in order.
    pub searched: Vec<String>,
    pub failures: Vec<DepFailure>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DepsOptions {
    /// Recurse into subfolders of a folder input.
    pub recursive: bool,
    /// Game folders searched after the model's own tree; `None` uses the
    /// configured games.
    pub game_dirs: Option<Vec<PathBuf>>,
    /// Folder searched before every other root (`--with`), so files not
    /// packed yet are listed with origin `override`.
    pub with: Option<PathBuf>,
}

/// Dependencies of every model the inputs name (files, folders,
/// wildcards, `pkg.vpk:models/x.mdl`), merged into one list. A model
/// that cannot be read is a failure in the report; when no model could
/// be read at all, the first error is returned instead.
pub fn deps(inputs: &[String], opts: &DepsOptions) -> Result<DepsReport> {
    Sources::check_override(opts.with.as_deref())?;
    let dirs = opts.game_dirs.clone().unwrap_or_else(configured_games);
    let mut run = Run {
        games: Sources::games(&dirs),
        with: opts.with.clone(),
        walk: Walk::default(),
        sources: HashMap::new(),
        searched: Vec::new(),
        errors: Vec::new(),
    };
    for arg in inputs {
        match crate::source::expand(arg, opts.recursive) {
            Ok(batch) => input(&mut run, &batch),
            // A malformed argument is the caller's mistake, as in export.
            Err(e) if e.exit_code() == crate::ExitCode::Usage => return Err(e),
            Err(e) => run.errors.push((arg.clone(), e)),
        }
    }
    if run.walk.models.is_empty() && !run.errors.is_empty() {
        return Err(run.errors.remove(0).1);
    }
    Ok(run.walk.finish(run.searched, run.errors))
}

struct Run {
    /// Game roots, opened once for every tree.
    games: Sources,
    with: Option<PathBuf>,
    walk: Walk,
    /// One `Sources` per model tree or package: models from different
    /// trees in one folder must each find their own materials.
    sources: HashMap<String, Sources>,
    searched: Vec<String>,
    errors: Vec<(String, crate::ServiceError)>,
}

fn input(run: &mut Run, batch: &crate::source::Batch) {
    let model_arg = |stem: &str| match &batch.package {
        Some(p) => format!("{}:{stem}.mdl", p.path().display()),
        None => format!("{stem}.mdl"),
    };
    for stem in &batch.stems {
        let arg = model_arg(stem);
        let key = match &batch.package {
            Some(p) => p.path().display().to_string(),
            None => tree_root(Path::new(&arg)).map_or(String::new(), |r| r.display().to_string()),
        };
        run.walk.tree.clone_from(&key);
        let sources = run.sources.entry(key).or_insert_with(|| {
            let sources = Sources::with_model(&arg, &run.games).with_override(run.with.as_deref());
            for label in sources.describe() {
                if !run.searched.contains(&label) {
                    run.searched.push(label);
                }
            }
            sources
        });
        if let Err(e) = model::root(&mut run.walk, sources, batch, stem) {
            run.errors.push((arg, e));
        }
    }
}

/// Options that search only the configured game called `name`; unknown
/// names are a usage error so a typo is not read as "no game".
pub fn options_for_game(name: &str, recursive: bool) -> Result<DepsOptions> {
    let g = crate::tools::game(name)?;
    Ok(DepsOptions {
        recursive,
        game_dirs: Some(vec![g.game_dir]),
        with: None,
    })
}

fn configured_games() -> Vec<PathBuf> {
    crate::tools::config_get()
        .map(|c| c.games.into_iter().map(|g| g.game_dir).collect())
        .unwrap_or_default()
}
