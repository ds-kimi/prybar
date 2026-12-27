mod groups;

use super::walk::Walk;
use super::{Dep, Kind};
use crate::texture::{Located, Place, Sources};
use prybar_mdl::ModelIr;
use std::path::PathBuf;

/// Files the engine loads next to a Source model, in that order.
const SUFFIXES: [&str; 7] = [
    ".vvd",
    ".dx90.vtx",
    ".dx80.vtx",
    ".sw.vtx",
    ".vtx",
    ".phy",
    ".ani",
];

/// Where one of a model's own files is (`path` is the `.mdl` game path):
/// next to it on disk for a loose model, so a game copy of the same path
/// never stands in for it, else through the sources.
pub(super) fn own(
    sources: &Sources,
    path: &str,
    disk: Option<&str>,
    suffix: &str,
) -> Option<Located> {
    let Some(stem) = disk else {
        let stem = path.strip_suffix(".mdl").unwrap_or(path);
        return sources.locate(&format!("{stem}{suffix}"));
    };
    let file = PathBuf::from(format!("{stem}{suffix}"));
    let folder = file.parent().map(|p| p.display().to_string());
    file.is_file().then(|| Located {
        location: folder.unwrap_or_default(),
        place: Place::Loose,
        file,
    })
}

/// Every companion that exists; a `.vvd` or `.vtx` that a model with
/// meshes cannot load without is listed as missing.
pub(super) fn companions(
    walk: &mut Walk,
    sources: &Sources,
    path: &str,
    disk: Option<&str>,
    ir: &ModelIr,
) {
    let stem = path.strip_suffix(".mdl").unwrap_or(path);
    // GoldSrc keeps textures in `<name>t.mdl` and long animations in groups.
    let goldsrc: &[&str] = &["t.mdl"];
    let suffixes = if ir.version <= 14 { goldsrc } else { &SUFFIXES };
    if ir.version <= 14 {
        groups::groups(walk, sources, path, disk);
    }
    let mut found = Vec::new();
    for s in suffixes {
        if let Some(at) = own(sources, path, disk, s) {
            found.push(*s);
            let file = format!("{stem}{s}");
            walk.add(Dep::at(Kind::Companion, &file, Some(at), Some(path)));
        }
    }
    if needs_geometry(ir) {
        let vtx = found.iter().any(|s| s.ends_with(".vtx"));
        for (have, s) in [(found.contains(&".vvd"), ".vvd"), (vtx, ".dx90.vtx")] {
            let file = format!("{stem}{s}");
            if !have {
                walk.add(Dep::at(Kind::Companion, &file, None, Some(path)));
            }
        }
    }
}

/// MDL 44-52 keep vertices in `.vvd` and strips in `.vtx`; MDL 53 embeds
/// both, older versions have their own layout.
fn needs_geometry(ir: &ModelIr) -> bool {
    (44..=52).contains(&ir.version)
        && ir
            .body_parts
            .iter()
            .flat_map(|b| &b.models)
            .any(|m| !m.meshes.is_empty())
}
