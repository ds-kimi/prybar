use glam::DVec3;
use prybar_mdl::anim::math::quat_to_euler;
use prybar_mdl::ir::{Bone, ModelIr, Pose};
use prybar_scene::pose;

use crate::bones::after::{to_bone, unturned};

/// Adds a bone turned like the model. Its place on `parent` comes from what
/// takes the mesh to that one, so it carries its vertices to where that did
/// in every frame there is.
pub fn push(ir: &mut ModelIr, name: String, parent: usize, at: DVec3) -> usize {
    let local = to_bone(ir, parent).then(unturned(at));
    let quat = local.rot.as_quat().to_array();
    let position = local.pos.as_vec3().to_array();
    let [x, y, z] = (-at.as_vec3()).to_array();
    let new = Bone {
        name,
        parent: parent as i32,
        position,
        quat,
        rotation: quat_to_euler(quat),
        pose_to_bone: [[1.0, 0.0, 0.0, x], [0.0, 1.0, 0.0, y], [0.0, 0.0, 1.0, z]],
        procedural: None,
        ..ir.bones[parent].clone()
    };
    frames(ir, Pose { position, quat });
    let count = ir.bones.len();
    for s in &mut ir.sequences {
        if !s.bone_weights.is_empty() {
            s.bone_weights.resize(count, 1.0);
            s.bone_weights.push(s.bone_weights[parent]);
        }
    }
    ir.bones.push(new);
    count
}

/// One more pose in every frame: at rest, for a layer no change.
fn frames(ir: &mut ModelIr, own: Pose) {
    let rest = pose::store(&ir.bones, &[], None);
    let still = Pose {
        position: [0.0; 3],
        quat: [0.0, 0.0, 0.0, 1.0],
    };
    for a in &mut ir.animations {
        let delta = a.flags & pose::DELTA != 0;
        for f in &mut a.frames {
            f.truncate(rest.len());
            let lost = rest[f.len()..].iter();
            f.extend(lost.map(|r| if delta { still } else { *r }));
            f.push(if delta { still } else { own });
        }
    }
}
