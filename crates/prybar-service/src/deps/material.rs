use super::walk::{located, Walk};
use super::{params, Dep, Kind};
use crate::texture::{chain_with_paths, find_vmt, Broken, Sources};
use prybar_mdl::ModelIr;

/// One material slot: its VMT (first `$cdmaterials` folder holding it),
/// the VMTs it includes, and every texture the chain names.
pub(super) fn material(walk: &mut Walk, sources: &Sources, ir: &ModelIr, name: &str, by: &str) {
    let (tried, found) = find_vmt(ir, name, sources);
    let Some((path, f)) = found else {
        let first = tried.first().cloned().unwrap_or_default();
        let mut dep = Dep::at(Kind::Material, &first, None, Some(by));
        if tried.len() > 1 {
            dep.tried = tried;
        }
        walk.add(dep);
        return;
    };
    walk.add(Dep::at(Kind::Material, &path, Some(located(&f)), Some(by)));
    if !walk.walked.insert((walk.tree.clone(), path.clone())) {
        return;
    }
    let text = String::from_utf8_lossy(&f.bytes).into_owned();
    let (chain, includes, broken) = chain_with_paths(text, sources);
    // A chain that stops at a missing include already lists it missing;
    // cycles, depth and read errors need a note.
    if let Some(Broken::Other(why)) = broken {
        walk.notes.push(format!("{path}: {why}"));
    }
    included(walk, sources, &path, &includes, chain.len());
    for tex in params::textures(&chain) {
        let tex = format!("materials/{tex}.vtf");
        let at = sources.locate(&tex);
        walk.add(Dep::at(Kind::Texture, &tex, at, Some(&path)));
    }
}

/// The VMTs a patch chain includes, each needed by the one before it.
/// Only the first `read` were found: the chain stops at a missing one.
fn included(walk: &mut Walk, sources: &Sources, top: &str, includes: &[String], read: usize) {
    let mut parent = top.to_owned();
    for (i, inc) in includes.iter().enumerate() {
        let at = (read > i + 1).then(|| sources.locate(inc)).flatten();
        walk.add(Dep::at(Kind::Material, inc, at, Some(&parent)));
        parent.clone_from(inc);
    }
}
