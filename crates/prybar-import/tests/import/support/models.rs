use prybar_mdl::ir::{BodyPart, Bone, ModelIr, SubModel};
use prybar_testkit::models;

/// The shared rig with a third bone, switch points, a second body part
/// whose blank comes first, and header data to carry over.
pub fn rig() -> ModelIr {
    let mut ir = models::rig();
    let quad = &mut ir.body_parts[0].models[0];
    quad.lods[1].switch_point = 15.0;
    let hat = SubModel {
        name: "dir/hat.smd".into(),
        ..quad.clone()
    };
    let blank = ir.body_parts[0].models[1].clone();
    ir.body_parts.push(BodyPart {
        name: "hat".into(),
        base: 2,
        models: vec![blank, hat],
    });
    ir.body_parts[0].base = 1;
    ir.bones.push(leg());
    ir.surface_prop = "flesh".into();
    ir.material_dirs = vec!["models/test/".into()];
    ir
}

/// A sibling of `arm` that sorts before it, as Blender would list it.
fn leg() -> Bone {
    Bone {
        name: "a_leg".into(),
        parent: 0,
        position: [3.0, -2.0, 1.0],
        quat: [0.0, 0.0, 0.0, 1.0],
        pose_to_bone: [
            [1.0, 0.0, 0.0, -3.0],
            [0.0, 1.0, 0.0, 2.0],
            [0.0, 0.0, 1.0, -1.0],
        ],
        ..Bone::default()
    }
}

/// A static prop as studiomdl leaves it: one bone holds everything.
pub fn prop() -> ModelIr {
    let mut ir = models::rig();
    ir.bones.truncate(1);
    ir.bones[0].name = "static_prop".into();
    ir.flags = 0x10;
    for v in &mut ir.body_parts[0].models[0].vertices {
        v.weights = vec![(0, 1.0)];
    }
    ir.body_parts[0].base = 1;
    ir
}
