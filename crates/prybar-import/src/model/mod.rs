mod finish;
mod header;

use glam::DMat4;
use prybar_gltf::Units;
use prybar_mdl::ir::{Material, ModelIr};

use crate::material::{self, Made};
use crate::mesh::Context;
use crate::read::{self, Files};
use crate::report::ImportReport;
use crate::skeleton;
use crate::tree::Tree;
use crate::{origin, parts, space, Error, Import, Options};

/// Reads a `.glb` or `.gltf` (`data`), asking `files` for the buffers it
/// keeps in other files.
pub fn import(data: &[u8], files: &mut dyn Files, opts: &Options) -> Result<Import, Error> {
    let mut report = ImportReport::default();
    let doc = read::open(data, files, &mut report)?;
    let tree = Tree::new(&doc.gltf);
    let (origin, mut record, units) = origin::find(&doc.gltf, &tree, &mut report);
    let to = measure(opts, units)?;
    record.iter_mut().for_each(|r| space::follow(r, &to));
    let known = record.as_ref();
    let skeleton = skeleton::build(&doc, &tree, &to, known, &mut report)?;
    let mut cx = Context::new((&doc, &tree), to, &skeleton, &mut report, known);
    let body_parts = parts::parts(&mut cx, known)?;
    let (made, skins) = cx.slots.finish();
    let mut ir = ModelIr {
        body_parts,
        skins,
        materials: made.iter().map(material).collect(),
        ..header::header(&doc, skeleton, known, opts)
    };
    let (materials, images) = material::looks((&doc, files), &made, known, &mut report);
    finish::finish(&mut ir, &doc, known, &mut report);
    Ok(Import {
        ir,
        materials,
        images,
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

fn material(made: &Made) -> Material {
    Material {
        name: made.name.clone(),
        flags: 0,
    }
}
