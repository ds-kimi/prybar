//! One sub-model's vertices as accessors, and its triangles as one
//! primitive per material.

mod weights;

use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::{Scene, STRIDE};
use serde_json::{json, Value};

use crate::buffer::Builder;
use crate::material::Materials;

/// POSITION, NORMAL, TEXCOORD_0 and, when the model has `bones`,
/// JOINTS_0 and WEIGHTS_0. `None` when the scene has no vertex. Values
/// are cleaned on the way out: glTF rejects NaN, non-unit normals and
/// weights that do not sum to one.
pub fn attributes(scene: &Scene, bones: usize, buf: &mut Builder) -> Option<Value> {
    let verts = scene.vertices.as_chunks::<STRIDE>().0;
    if verts.is_empty() {
        return None;
    }
    let fin = |x: f32| if x.is_finite() { x } else { 0.0 };
    let pos: Vec<f32> = verts
        .iter()
        .flat_map(|v| v[0..3].iter().map(|&x| fin(x)))
        .collect();
    let nrm: Vec<f32> = verts.iter().flat_map(|v| unit(&v[3..6])).collect();
    let uv: Vec<f32> = verts
        .iter()
        .flat_map(|v| v[6..8].iter().map(|&x| fin(x)))
        .collect();
    let mut attrs = json!({
        "POSITION": buf.floats(&pos, (3, "VEC3"), true),
        "NORMAL": buf.floats(&nrm, (3, "VEC3"), false),
        "TEXCOORD_0": buf.floats(&uv, (2, "VEC2"), false),
    });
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
    mats: &mut Materials,
    buf: &mut Builder,
) -> Vec<Value> {
    let mut out = Vec::new();
    for part in &scene.parts {
        let range = part.first as usize..(part.first + part.count) as usize;
        let Some(tris) = scene.indices.get(range) else {
            continue;
        };
        out.push(json!({
            "attributes": attrs,
            "indices": buf.indices(tris),
            "material": mats.get(ir, part.material),
        }));
    }
    out
}

/// A stored normal made unit length; a zero or broken one points up.
fn unit(n: &[f32]) -> [f32; 3] {
    let v = glam::Vec3::new(n[0], n[1], n[2]);
    // Dividing by the largest component first keeps a huge normal from
    // overflowing its length to inf and collapsing to zero.
    let big = v.abs().max_element();
    if !(v.is_finite() && big > 0.0) {
        return [0.0, 0.0, 1.0];
    }
    (v / big).normalize().to_array()
}
