use std::collections::HashMap;

use glam::{DMat4, DQuat, DVec3};
use prybar_gltf::convention::Names;
use prybar_mdl::anim::math::quat_to_euler;
use prybar_mdl::ir::Bone;

use crate::read::Gltf;
use crate::report::ImportReport;
use crate::space::rigid;
use crate::tree::Tree;

const MIRRORED: &str = "is mirrored, which Source cannot do; it is turned instead";

/// One bone per node of `order`, which `index` numbers, posed by `binds`
/// (joint to Source).
pub fn all(
    gltf: &Gltf,
    tree: &Tree,
    (order, index): (&[usize], &HashMap<usize, u8>),
    binds: &HashMap<usize, DMat4>,
    report: &mut ImportReport,
) -> Vec<Bone> {
    let mut names = Names::default();
    let (mut world, mut out) = (Vec::new(), Vec::new());
    for &node in order {
        let raw = &gltf.nodes[node].name;
        let name = names.unique(raw, "bone");
        if name != *raw {
            report.warn(format!("Bone {raw:?} was renamed to {name:?}"));
        }
        let bind = binds.get(&node);
        if bind.is_some_and(|m| m.determinant() < 0.0) {
            report.warn(format!("Bone {name} {MIRRORED}"));
        }
        let own = bind
            .and_then(rigid)
            .unwrap_or((DQuat::IDENTITY, DVec3::ZERO));
        let parent = tree.ancestors(node).find_map(|a| index.get(&a));
        let parent = parent.map(|&p| usize::from(p));
        let parent = parent.and_then(|p| Some((p, *world.get(p)?)));
        out.push(bone(name, parent, own));
        world.push(own);
    }
    out
}

type Place = (DQuat, DVec3);

/// A bone at `own` in model space, under `parent` (its index and place).
fn bone(name: String, parent: Option<(usize, Place)>, own: Place) -> Bone {
    let (above, base) = parent.map_or((DQuat::IDENTITY, DVec3::ZERO), |p| p.1);
    let undo = above.inverse();
    let quat = (undo * own.0).normalize().as_quat().to_array();
    let inverse = DMat4::from_rotation_translation(own.0, own.1).inverse();
    let row = |r: usize| inverse.row(r).as_vec4().to_array();
    Bone {
        name,
        parent: parent.and_then(|p| i32::try_from(p.0).ok()).unwrap_or(-1),
        position: (undo * (own.1 - base)).as_vec3().to_array(),
        quat,
        rotation: quat_to_euler(quat),
        pose_to_bone: [row(0), row(1), row(2)],
        ..Bone::default()
    }
}

/// A root bone at the origin.
pub fn fixed(name: &str) -> Bone {
    bone(name.into(), None, (DQuat::IDENTITY, DVec3::ZERO))
}
