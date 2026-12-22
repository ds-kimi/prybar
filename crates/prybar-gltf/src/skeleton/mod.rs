//! Bones as a node tree under the root node, plus the skin that binds
//! the meshes to them.

use glam::{Mat4, Quat, Vec3, Vec4};
use prybar_mdl::ir::{Bone, ModelIr};
use prybar_scene::pose;
use serde_json::{json, Value};

use crate::buffer::Builder;

/// Where the armature landed: `root` is its node, `bones[i]` the node of
/// bone `i` (joint `i` of `skin`).
#[derive(Debug)]
pub struct Skeleton {
    pub root: usize,
    pub bones: Vec<usize>,
    pub skin: Value,
}

/// Pushes `root` and one node per bone. A bone whose parent is not an
/// earlier bone hangs off the root, as `prybar-scene` poses it. `None`
/// for a model without bones.
pub fn build(
    ir: &ModelIr,
    root: Value,
    nodes: &mut Vec<Value>,
    buf: &mut Builder,
) -> Option<Skeleton> {
    if ir.bones.is_empty() {
        return None;
    }
    let at = nodes.len();
    nodes.push(root);
    let bones: Vec<usize> = (0..ir.bones.len()).map(|i| at + 1 + i).collect();
    nodes.extend(ir.bones.iter().map(bone_node));
    link(ir, at, &bones, nodes);
    let world = pose::compose(&ir.bones, &[]);
    let ibm: Vec<f32> = ir
        .bones
        .iter()
        .zip(&world)
        .flat_map(|(b, w)| inverse_bind(b, w).to_cols_array())
        .collect();
    let acc = buf.floats(&ibm, (16, "MAT4"), false);
    let skin = json!({ "joints": bones, "skeleton": at, "inverseBindMatrices": acc });
    Some(Skeleton {
        root: at,
        bones,
        skin,
    })
}

fn link(ir: &ModelIr, root: usize, bones: &[usize], nodes: &mut [Value]) {
    let mut kids: Vec<Vec<usize>> = vec![Vec::new(); bones.len()];
    let mut top = Vec::new();
    for (i, b) in ir.bones.iter().enumerate() {
        match pose::parent(b, i) {
            Some(p) => kids[p].push(bones[i]),
            None => top.push(bones[i]),
        }
    }
    nodes[root]["children"] = json!(top);
    for (i, k) in kids.into_iter().enumerate() {
        if !k.is_empty() {
            nodes[bones[i]]["children"] = json!(k);
        }
    }
}

/// Bind pose in parent space. Broken values fall back to identity, the
/// same way `prybar-scene` composes them.
fn bone_node(b: &Bone) -> Value {
    let t = Vec3::from_array(b.position);
    let t = if t.is_finite() { t } else { Vec3::ZERO };
    let q = Quat::from_array(b.quat);
    // A huge but finite quat overflows its length to inf and would
    // normalize to all zeros.
    let len = q.length_squared();
    let q = if q.is_finite() && len.is_finite() && len > 1e-8 {
        q.normalize()
    } else {
        Quat::IDENTITY
    };
    json!({ "name": b.name, "translation": t.to_array(), "rotation": q.to_array() })
}

/// The stored `pose_to_bone`, or the inverse of the composed bind pose
/// when the stored one is broken (NaN or singular), so no vertex
/// collapses. The bottom row is forced to exactly 0 0 0 1, which glTF
/// requires of inverse bind matrices.
pub fn inverse_bind(b: &Bone, world: &Mat4) -> Mat4 {
    let stored = pose::inverse_bind(&b.pose_to_bone);
    let ok = |m: &Mat4| m.is_finite() && m.determinant().abs() > 1e-12;
    let mut m = if ok(&stored) { stored } else { world.inverse() };
    if !ok(&m) {
        m = Mat4::IDENTITY;
    }
    m.x_axis.w = 0.0;
    m.y_axis.w = 0.0;
    m.z_axis.w = 0.0;
    m.w_axis = Vec4::new(m.w_axis.x, m.w_axis.y, m.w_axis.z, 1.0);
    m
}
