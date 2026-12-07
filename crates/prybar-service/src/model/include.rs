//! `$includemodel` files found and merged into the model before export
//! or render, so a player model plays its shared animations.

use crate::texture::{normalize, Sources};
use prybar_mdl::ModelIr;
use serde::Serialize;
use std::collections::HashSet;

/// Include chains deeper than this are cut; real ones are 1 to 3 deep.
const MAX_DEPTH: usize = 16;

/// One included model whose sequences were added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IncludedFile {
    /// Game path, e.g. `models/m_anm.mdl`.
    pub path: String,
    /// Sequences added from it; a name the model already has is not.
    pub sequences: usize,
}

/// What [`merge`] pulled in, and what it could not.
#[derive(Debug, Default)]
pub struct Included {
    pub files: Vec<IncludedFile>,
    pub notes: Vec<String>,
}

/// Merges into `ir` the sequences of every `$includemodel` it names, and
/// those their own includes name, found through `sources` the way the
/// engine finds them (by game path, the model's tree first). A missing or
/// broken include is a note: the model is still worth exporting.
pub fn merge(ir: &mut ModelIr, sources: &Sources) -> Included {
    let mut out = Included::default();
    let mut seen = HashSet::new();
    let own = game_path(&ir.name);
    let first = ir.include_models.iter().rev();
    let mut todo: Vec<(String, usize)> = first.map(|m| (game_path(&m.path), 0)).collect();
    while let Some((path, depth)) = todo.pop() {
        if depth > MAX_DEPTH || !seen.insert(path.clone()) {
            continue;
        }
        let inc = match open(sources, &path) {
            Ok(inc) => inc,
            // The model naming itself back: it is already here.
            Err(_) if path == own => continue,
            Err(e) => {
                out.notes.push(format!("$includemodel {path}: {e}"));
                continue;
            }
        };
        add(ir, &inc, &path, &mut out);
        let next = inc.include_models.iter().rev();
        todo.extend(next.map(|m| (game_path(&m.path), depth + 1)));
    }
    out
}

/// Merges one opened include and files what it gave, or a note when it
/// animates another skeleton.
fn add(ir: &mut ModelIr, inc: &ModelIr, path: &str, out: &mut Included) {
    let m = prybar_scene::include::include(ir, inc);
    if m.sequences > 0 {
        let (path, sequences) = (path.to_owned(), m.sequences);
        out.files.push(IncludedFile { path, sequences });
    }
    if m.truncated > 0 {
        let n = m.truncated;
        out.notes.push(format!(
            "$includemodel {path}: {n} sequences left out, the model has too many animations"
        ));
    }
    if m.sequences == 0 && m.unmatched_bones == ir.bones.len() && !inc.sequences.is_empty() {
        out.notes.push(format!(
            "$includemodel {path}: no bone name in common, its sequences were left out"
        ));
    }
}

/// The included model with the `.ani` next to it, when there is one.
fn open(sources: &Sources, path: &str) -> crate::Result<ModelIr> {
    let mdl = sources
        .read(path)?
        .ok_or_else(|| crate::ServiceError::NotFound(path.to_owned()))?;
    let ani_path = format!("{}.ani", path.strip_suffix(".mdl").unwrap_or(path));
    let ani = sources.read(&ani_path).ok().flatten().map(|f| f.bytes);
    prybar_mdl::parse_with_ani(&mdl.bytes, ani.as_deref())
        .map_err(|e| crate::ServiceError::invalid(path, e))
}

/// The path an `$includemodel` name is loaded by: below `models/`,
/// lower case, `/`-separated, ending in `.mdl`.
pub fn game_path(raw: &str) -> String {
    let mut path = normalize(raw);
    if !path.starts_with("models/") {
        path = format!("models/{path}");
    }
    if !path.ends_with(".mdl") {
        path.push_str(".mdl");
    }
    path
}
