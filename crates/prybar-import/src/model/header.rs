use prybar_gltf::convention::Record;
use prybar_mdl::ir::{IncludeModel, ModelIr};

use crate::read::Doc;
use crate::skeleton::Skeleton;
use crate::{material, Options};

/// `$staticprop`.
const STATIC_PROP: i32 = 0x10;
/// The version studiomdl writes for Source 2013 games.
const VERSION: i32 = 48;

/// Everything but the meshes and their materials.
pub fn header(doc: &Doc, skeleton: Skeleton, known: Option<&Record>, opts: &Options) -> ModelIr {
    let record = known.cloned().unwrap_or_default();
    let recorded = Some(record.modelname).filter(|n| !n.is_empty());
    let name = opts.name.clone().or(recorded);
    let include = |path| IncludeModel {
        path,
        ..IncludeModel::default()
    };
    let name = name.unwrap_or_else(|| format!("{}.mdl", opts.stem));
    ModelIr {
        version: VERSION,
        flags: flags(doc, &skeleton, record.flags),
        illum_position: record.illum_position.unwrap_or_default(),
        eye_position: record.eye_position.unwrap_or_default(),
        surface_prop: record.surface_prop,
        bones: skeleton.bones,
        material_dirs: known.map_or_else(|| vec![folder(&name)], |_| record.material_dirs),
        name,
        include_models: record.include_models.into_iter().map(include).collect(),
        ..ModelIr::default()
    }
}

/// `recorded` flags, with `$staticprop` as the skeleton now calls for.
fn flags(doc: &Doc, skeleton: &Skeleton, recorded: i32) -> i32 {
    let mut flags = recorded;
    if skeleton.skins.is_empty() && doc.gltf.animations.is_empty() {
        flags |= STATIC_PROP;
    }
    // studiomdl folds every bone of a static prop into one.
    if skeleton.bones.len() > 1 {
        flags &= !STATIC_PROP;
    }
    flags
}

/// `$cdmaterials` of a new model: a folder of its own, by its name.
fn folder(model: &str) -> String {
    let clean = material::clean(model.strip_suffix(".mdl").unwrap_or(model));
    let own = Some(clean.as_str()).filter(|c| !c.is_empty());
    format!("models/{}/", own.unwrap_or("imported"))
}
