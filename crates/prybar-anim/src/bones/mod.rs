//! Bones for things that have too few: parts of the mesh get one of their
//! own, or a row of them. What the model does now looks the same after.

mod after;
mod mesh;
mod put;
mod spec;

pub use mesh::{pieces, Piece};
pub use spec::{BonesSpec, NewBone, Take};

use prybar_mdl::ir::ModelIr;
use serde::Serialize;

use crate::rig::short;
use crate::{Error, MAX_BONES};
use mesh::Shapes;

/// `STUDIOHDR_FLAGS_STATIC_PROP`: studiomdl gives such a model one bone.
const STATIC_PROP: i32 = 0x10;

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Added {
    pub added: Vec<AddedBone>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AddedBone {
    pub name: String,
    pub parent: String,
    /// What it turns around, in the model. Its axes are the model's.
    pub at: [f64; 3],
    /// Vertices it moves, of all levels of detail.
    pub vertices: usize,
}

/// Adds the bones of `spec` to `ir`. After an error `ir` may have some.
pub fn add(ir: &mut ModelIr, spec: &BonesSpec) -> Result<Added, Error> {
    let first = ir.bones.len();
    let more: usize = spec.bones.iter().map(|b| b.chain.unwrap_or(1)).sum();
    if first == 0 {
        return Err(Error::Model("The model has no bone to start from".into()));
    }
    if first + more > MAX_BONES {
        let why = format!(
            "The model would have {} bones, Source allows {MAX_BONES}",
            first + more
        );
        return Err(Error::Limit(why));
    }
    let shapes = Shapes::new(ir);
    let mut out = Added::default();
    for (i, b) in spec.bones.iter().enumerate() {
        put::bone(ir, &shapes, (&format!("bones[{i}]"), b), &mut out.warnings)?;
    }
    if ir.version > 14 && ir.flags & STATIC_PROP != 0 {
        ir.flags &= !STATIC_PROP;
        let what = "The model was a $staticprop, which has one bone: it no longer is";
        out.warnings.push(what.into());
    }
    told(ir, first, &mut out);
    Ok(out)
}

/// What the new bones move in the end, and the boxes that go with it.
fn told(ir: &mut ModelIr, first: usize, out: &mut Added) {
    let extents = after::of(ir, first);
    for (b, e) in ir.bones[first..].iter().zip(&extents) {
        if e.vertices == 0 {
            let what = "moves no vertices: another one took them, or the mesh has too few there";
            out.warnings.push(format!("{} {what}", b.name));
        }
        out.added.push(AddedBone {
            name: b.name.clone(),
            parent: ir.bones[b.parent as usize].name.clone(),
            at: short(e.at),
            vertices: e.vertices,
        });
    }
    after::hitboxes(ir, first, &extents);
    after::split(ir, first, &extents, &mut out.warnings);
}
