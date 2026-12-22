//! One sub-model's vertices as accessors, and its triangles as one
//! primitive per material.

mod tangent;
#[cfg(test)]
mod tests;
pub mod weights;
#[cfg(test)]
mod weights_tests;

use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::{Scene, STRIDE};
use serde_json::{json, Value};

use crate::buffer::Builder;
use crate::material::Materials;

/// POSITION, NORMAL, TEXCOORD_0, TANGENT when `tangents` gives the
/// index lists of the LODs to build it from (a material has a normal
/// map) and, when the model has `bones`, JOINTS_0 and
/// WEIGHTS_0. `None` when the scene has no vertex. Values are cleaned on
/// the way out: glTF rejects NaN, non-unit normals and weights that do
/// not sum to one.
pub fn attributes(
    scene: &Scene,
    (bones, tangents): (usize, Option<&[Vec<u32>]>),
    buf: &mut Builder,
) -> Option<Value> {
    let verts = scene.vertices.as_chunks::<STRIDE>().0;
    if verts.is_empty() {
        return None;
    }
    let (pos, nrm, uv) = columns(verts);
    let mut attrs = json!({
        "POSITION": buf.floats(&pos, (3, "VEC3"), true),
        "NORMAL": buf.floats(&nrm, (3, "VEC3"), false),
        "TEXCOORD_0": buf.floats(&uv, (2, "VEC2"), false),
    });
    if let Some(lods) = tangents {
        let tan = tangent::all(&pos, &nrm, &uv, lods);
        attrs["TANGENT"] = buf.floats(&tan, (4, "VEC4"), false).into();
    }
    if bones > 0 {
        let (j, w) = weights::all(&scene.weights, verts.len(), bones);
        attrs["JOINTS_0"] = buf.joints(&j).into();
        attrs["WEIGHTS_0"] = buf.floats(&w, (4, "VEC4"), false).into();
    }
    Some(attrs)
}

/// One primitive per part of `scene`, all sharing `attrs`.
pub fn primitives(
    ir: &ModelIr,
    scene: &Scene,
    attrs: &Value,
    mats: &mut Materials<'_>,
    buf: &mut Builder,
) -> Vec<Value> {
    let mut out = Vec::new();
    for part in &scene.parts {
        let range = part.first as usize..(part.first + part.count) as usize;
        let Some(tris) = scene.indices.get(range) else {
            continue;
        };
        let mut prim = json!({
            "attributes": attrs,
            "indices": buf.indices(tris),
            "material": mats.get(ir, part.material, buf),
        });
        if let Some(ext) = mats.variants(ir, part.slot, buf) {
            prim["extensions"] = ext;
        }
        out.push(prim);
    }
    out
}

/// A stored normal made unit length; a zero or broken one points up.
pub(crate) fn unit(n: &[f32]) -> [f32; 3] {
    let v = glam::Vec3::new(n[0], n[1], n[2]);
    // Dividing by the largest component first keeps a huge normal from
    // overflowing its length to inf and collapsing to zero.
    let big = v.abs().max_element();
    if !(v.is_finite() && big > 0.0) {
        return [0.0, 0.0, 1.0];
    }
    (v / big).normalize().to_array()
}

/// Positions, unit normals and UVs as flat arrays, NaN and infinity
/// replaced by zero.
fn columns(verts: &[[f32; STRIDE]]) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let fin = |x: f32| if x.is_finite() { x } else { 0.0 };
    let pick = |r: std::ops::Range<usize>| -> Vec<f32> {
        verts
            .iter()
            .flat_map(|v| v[r.clone()].iter().map(|&x| fin(x)))
            .collect()
    };
    let nrm = verts.iter().flat_map(|v| unit(&v[3..6])).collect();
    (pick(0..3), nrm, pick(6..8))
}
