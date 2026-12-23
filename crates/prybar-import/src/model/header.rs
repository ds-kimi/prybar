use prybar_gltf::convention::Record;
use prybar_mdl::ir::{IncludeModel, ModelIr};

use crate::read::Doc;
use crate::skeleton::Skeleton;
use crate::{material, Options};

/// `$staticprop`.
pub const STATIC_PROP: i32 = 0x10;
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
        flags: flags(
            doc,
            &skeleton,
            opts.like.as_ref().map_or(record.flags, |l| l.flags),
        ),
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

/// `$cdmaterials` of a new model: a folder of its own, by its name. One
/// without a usable letter gets a number made from it (FNV-1a), so two
/// such models do not write over each other's files.
fn folder(model: &str) -> String {
    let base = model.strip_suffix(".mdl").unwrap_or(model);
    let mix = |h: u32, b: u8| (h ^ u32::from(b)).wrapping_mul(0x0100_0193);
    match material::clean(base) {
        name if name.is_empty() => format!("models/{:08x}/", base.bytes().fold(0x811c_9dc5, mix)),
        name => format!("models/{name}/"),
    }
}
