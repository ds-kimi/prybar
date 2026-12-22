//! glTF skins as one Source skeleton, in bind pose.

mod bone;
mod joints;
mod order;
mod place;

use std::collections::HashMap;

use glam::DMat4;
use prybar_gltf::convention::Record;
use prybar_mdl::ir::Bone;

use crate::limits::{self, MAX_BONES};
use crate::read::Doc;
use crate::report::ImportReport;
use crate::tree::Tree;
use crate::Error;

/// The bone of a model that has none in the file: Source needs one.
pub const STATIC_BONE: &str = "static_prop";

pub struct Skeleton {
    pub bones: Vec<Bone>,
    /// The bone each joint node became.
    pub of_node: HashMap<usize, u8>,
    pub skins: Vec<Skin>,
}

impl Skeleton {
    /// For a file without joints.
    fn fixed() -> Self {
        Skeleton {
            bones: vec![bone::fixed(STATIC_BONE)],
            of_node: HashMap::new(),
            skins: Vec::new(),
        }
    }
}

/// How the vertices of meshes using one glTF skin land in the model.
pub struct Skin {
    /// Mesh space to Source space, in bind pose.
    pub place: DMat4,
    /// Bone of each entry of `skin.joints`; `None` for Blender's helper
    /// joint, whose vertices have no weight of their own.
    pub bones: Vec<Option<u8>>,
}

/// All skins of the file merged by joint node. `space` takes the file's
/// world to Source's.
pub fn build(
    doc: &Doc,
    tree: &Tree,
    space: &DMat4,
    record: Option<&Record>,
    report: &mut ImportReport,
) -> Result<Skeleton, Error> {
    let joints = joints::real(doc, tree, record)?;
    let count = ("bones", joints.len().max(1), MAX_BONES);
    limits::check(report, count, joints::ADVICE)?;
    if joints.is_empty() {
        return Ok(Skeleton::fixed());
    }
    let (mut binds, mut places) = (HashMap::new(), Vec::new());
    for skin in &doc.gltf.skins {
        places.push(place::skin(doc, tree, (skin, space), &mut binds, report)?);
    }
    let order = order::order(&doc.gltf, tree, &joints, record);
    let of_node = number(&order);
    Ok(Skeleton {
        bones: bone::all(&doc.gltf, tree, (&order, &of_node), &binds, report),
        skins: skins(doc, places, &of_node),
        of_node,
    })
}

/// The bone index of each node of `order`; the bone limit fits a byte.
fn number(order: &[usize]) -> HashMap<usize, u8> {
    order.iter().copied().zip(0u8..).collect()
}

fn skins(doc: &Doc, places: Vec<DMat4>, of_node: &HashMap<usize, u8>) -> Vec<Skin> {
    let mut out = Vec::new();
    for (skin, place) in doc.gltf.skins.iter().zip(places) {
        let bones = skin.joints.iter().map(|j| of_node.get(j).copied());
        let bones = bones.collect();
        out.push(Skin { place, bones });
    }
    out
}
