use super::walk::{located, Walk};
use super::{companion, material, sound, Dep, Kind};
use crate::source::{Batch, Origin};
use crate::texture::{normalize, tree_root, Sources};
use crate::Result;
use prybar_mdl::ModelIr;
use std::path::Path;

/// `$includemodel` chains deeper than this are cut; real ones are 2 or 3.
const MAX_DEPTH: usize = 16;

/// One model the user named: loaded from where it lives (so its own
/// companions win over a game copy of the same path), then walked.
pub(super) fn root(walk: &mut Walk, sources: &Sources, batch: &Batch, stem: &str) -> Result<()> {
    let origin = batch.package.as_ref().map_or(Origin::Disk, Origin::Package);
    let ir = crate::model::load(origin, stem)?;
    let path = game_path(batch, stem, &ir);
    let disk = batch.package.is_none().then_some(stem);
    if walk.models.contains(&path) {
        walk.notes.push(format!(
            "{stem}: same game path as an earlier model, {path}; skipped"
        ));
        return Ok(());
    }
    let at = companion::own(sources, &path, disk, ".mdl");
    walk.models.push(path.clone());
    if walk.add(Dep::at(Kind::Model, &path, at, None)) {
        companion::companions(walk, sources, &path, disk, &ir);
        body(walk, sources, &ir, &path, 0);
    }
    Ok(())
}

/// The path the game loads the model by: below the folder that holds
/// `models/`, the package entry, or (for a model outside any tree) the
/// name the model stores for itself.
fn game_path(batch: &Batch, stem: &str, ir: &ModelIr) -> String {
    let file = format!("{stem}.mdl");
    if batch.package.is_some() {
        return normalize(&file);
    }
    let disk = Path::new(&file);
    let rel = tree_root(disk).and_then(|r| disk.strip_prefix(r).ok().map(Path::to_path_buf));
    if let Some(rel) = rel {
        return normalize(&rel.to_string_lossy());
    }
    let own = Path::new(&file).file_name().map(|n| n.to_string_lossy());
    let name = match normalize(&ir.name) {
        n if n.is_empty() => normalize(&own.unwrap_or_default()),
        n => n,
    };
    let name = name.strip_prefix("models/").unwrap_or(&name).to_owned();
    match name.ends_with(".mdl") {
        true => format!("models/{name}"),
        false => format!("models/{name}.mdl"),
    }
}

fn body(walk: &mut Walk, sources: &Sources, ir: &ModelIr, path: &str, depth: usize) {
    // GoldSrc models embed their textures; their names are not VMTs.
    if ir.version > 14 {
        for m in &ir.materials {
            material::material(walk, sources, ir, &m.name, path);
        }
    }
    sound::sounds(walk, sources, ir, path);
    for inc in &ir.include_models {
        included(walk, sources, &inc.path, path, depth + 1);
    }
}

/// An `$includemodel`: found by game path like the engine does, then
/// walked for its own companions, materials, sounds and includes.
fn included(walk: &mut Walk, sources: &Sources, raw: &str, by: &str, depth: usize) {
    let mut path = normalize(raw);
    if !path.starts_with("models/") {
        path = format!("models/{path}");
    }
    if !path.ends_with(".mdl") {
        path.push_str(".mdl");
    }
    let found = sources.read(&path).ok().flatten();
    let at = found.as_ref().map(located);
    if !walk.add(Dep::at(Kind::IncludedModel, &path, at, Some(by))) || depth > MAX_DEPTH {
        return;
    }
    let Some(f) = found else { return };
    match prybar_mdl::parse(&f.bytes) {
        Ok(ir) => {
            companion::companions(walk, sources, &path, None, &ir);
            body(walk, sources, &ir, &path, depth);
        }
        Err(e) => walk.notes.push(format!("{path}: {e}")),
    }
}
