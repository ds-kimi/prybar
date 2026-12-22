use glam::DMat4;
use prybar_gltf::convention::Record;
use prybar_gltf::Units;
use prybar_mdl::ir::{IncludeModel, Material, ModelIr};

use crate::mesh::Context;
use crate::read::{self, Doc, Files};
use crate::report::ImportReport;
use crate::skeleton::{self, Skeleton};
use crate::tree::Tree;
use crate::{finish, origin, parts, space, Error, Import, Options};

/// `$staticprop`.
const STATIC_PROP: i32 = 0x10;
/// The version studiomdl writes for Source 2013 games.
const VERSION: i32 = 48;

/// Reads a `.glb` or `.gltf` (`data`), asking `files` for the buffers it
/// keeps in other files.
pub fn import(data: &[u8], files: &mut dyn Files, opts: &Options) -> Result<Import, Error> {
    let mut report = ImportReport::default();
    let doc = read::open(data, files, &mut report)?;
    let tree = Tree::new(&doc.gltf);
    let (origin, mut record, units) = origin::find(&doc.gltf, &tree, &mut report);
    let to = measure(opts, units)?;
    if let Some(record) = &mut record {
        space::follow(record, &to);
    }
    let known = record.as_ref();
    let skeleton = skeleton::build(&doc, &tree, &to, known, &mut report)?;
    let mut cx = Context::new((&doc, &tree), to, &skeleton, &mut report, known);
    let body_parts = parts::parts(&mut cx, known)?;
    let names = std::mem::take(&mut cx.materials);
    let mut ir = ModelIr {
        body_parts,
        skins: vec![(0..names.len() as u16).collect()],
        materials: names.into_iter().map(material).collect(),
        ..header(&doc, skeleton, known, opts)
    };
    finish::finish(&mut ir, &doc, known, &mut report);
    Ok(Import {
        ir,
        report,
        origin,
        record,
    })
}

/// File space to Source space. `units` is what the file seems to use.
fn measure(opts: &Options, units: Units) -> Result<DMat4, Error> {
    let scale = opts.scale.unwrap_or(1.0);
    // A tiny or huge factor would flatten every bone to nothing.
    if !(1e-6..=1e6).contains(&scale) {
        return Err(Error::Invalid(format!("Scale {scale} is out of range")));
    }
    let units = opts.units.unwrap_or(units);
    Ok(space::to_source(units, scale, opts.up))
}

fn material(name: String) -> Material {
    Material { name, flags: 0 }
}

/// Everything but the meshes and their materials.
fn header(doc: &Doc, skeleton: Skeleton, record: Option<&Record>, opts: &Options) -> ModelIr {
    let record = record.cloned().unwrap_or_default();
    let recorded = Some(record.modelname).filter(|n| !n.is_empty());
    let name = opts.name.clone().or(recorded);
    let mut flags = record.flags;
    if skeleton.skins.is_empty() && doc.gltf.animations.is_empty() {
        flags |= STATIC_PROP;
    }
    // studiomdl folds every bone of a static prop into one.
    if skeleton.bones.len() > 1 {
        flags &= !STATIC_PROP;
    }
    let include = |path| IncludeModel {
        path,
        ..IncludeModel::default()
    };
    ModelIr {
        version: VERSION,
        name: name.unwrap_or_else(|| format!("{}.mdl", opts.stem)),
        flags,
        illum_position: record.illum_position.unwrap_or_default(),
        eye_position: record.eye_position.unwrap_or_default(),
        surface_prop: record.surface_prop,
        bones: skeleton.bones,
        material_dirs: record.material_dirs,
        include_models: record.include_models.into_iter().map(include).collect(),
        ..ModelIr::default()
    }
}
