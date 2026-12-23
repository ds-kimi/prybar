mod center;
mod defaults;
mod finish;
mod header;
mod merge;

use glam::DMat4;
use prybar_gltf::{convention::Record, Units};
use prybar_mdl::ir::{BodyPart, Material};

use crate::anim::{self, Clip, Rig};
use crate::like;
use crate::material::{self, Made};
use crate::mesh::Context;
use crate::read::{self, Files};
use crate::report::ImportReport;
use crate::skeleton;
use crate::tree::Tree;
use crate::{attach, flex, origin, parts, physics, space, Error, Import, Options, Origin};
use merge::Moving;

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
    let rig = Rig::new((&doc, &tree), to, &skeleton);
    let lost = (origin == Origin::Named).then_some(&opts.included);
    let clips = anim::all((&doc, known, lost), rig, &merge::rates(opts), &mut report)?;
    let mut cx = Context::new((&doc, &tree), to, &skeleton, &mut report, known);
    let (body_parts, moving) = shapes(&mut cx, (known, opts), clips)?;
    let flex_descs = flex::names(&mut cx.flexes, cx.report);
    let (made, skins) = cx.slots.finish();
    let mut ir = header::header(&doc, skeleton, known, opts);
    (ir.body_parts, ir.skins, ir.flex_descs) = (body_parts, skins, flex_descs);
    ir.materials = made.iter().map(material).collect();
    let (materials, images) = material::looks((&doc, files), &made, known, &mut report);
    Ok(Import {
        made_idle: merge::merge(&mut ir, moving, (known, opts), &mut report)?,
        ir,
        materials,
        images,
        report,
        origin,
        record,
    })
}

/// Everything read from the file's meshes and empties, `clips` along.
fn shapes(
    cx: &mut Context<'_>,
    (known, opts): (Option<&Record>, &Options),
    clips: Vec<Clip>,
) -> Result<(Vec<BodyPart>, Moving), Error> {
    // Blender drops the record by default, and orders objects its own way.
    let like = opts.like.as_ref().filter(|_| known.is_none());
    let like = like.map(|l| like::layout(l));
    let body_parts = parts::parts(cx, known.or(like.as_ref()))?;
    let attachments = attach::all(cx, known);
    let pieces = physics::all(cx)?;
    Ok((
        body_parts,
        Moving {
            clips,
            attachments,
            pieces,
        },
    ))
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
