// limits: allow fns -- one body in the ways a model and a file have it
use glam::{Quat, Vec3};
use prybar_mdl::ir::{ModelIr, Pose};
use prybar_scene::pose;

use crate::model::{bone, rest, sequence};

/// Name, parent, place in the model. Arms hang at an angle, the body faces
/// -y as Source models do.
const BODY: &[(&str, i32, [f32; 3])] = &[
    ("Pelvis", -1, [0.0, 0.0, 38.0]),
    ("Spine", 0, [0.0, 2.0, 42.0]),
    ("Spine1", 1, [0.0, 2.5, 46.0]),
    ("Spine2", 2, [0.0, 3.0, 50.0]),
    ("Spine4", 3, [0.0, 3.0, 58.0]),
    ("Neck1", 4, [0.0, 2.5, 61.0]),
    ("Head1", 5, [0.0, 0.7, 64.0]),
    ("L Clavicle", 4, [2.0, 2.0, 60.0]),
    ("L UpperArm", 7, [8.0, 2.0, 58.0]),
    ("L Forearm", 8, [15.5, 2.0, 49.0]),
    ("L Hand", 9, [23.0, 2.0, 40.0]),
    ("L Finger1", 10, [25.0, 1.0, 38.0]),
    ("R Clavicle", 4, [-2.0, 2.0, 60.0]),
    ("R UpperArm", 12, [-8.0, 2.0, 58.0]),
    ("R Forearm", 13, [-15.5, 2.0, 49.0]),
    ("R Hand", 14, [-23.0, 2.0, 40.0]),
    ("L Thigh", 0, [4.0, 0.0, 38.0]),
    ("L Calf", 16, [4.0, 0.5, 21.0]),
    ("L Foot", 17, [4.0, 1.8, 4.0]),
    ("L Toe0", 18, [4.3, -4.0, 0.5]),
    ("R Thigh", 0, [-4.0, 0.0, 38.0]),
    ("R Calf", 20, [-4.0, 0.5, 21.0]),
    ("R Foot", 21, [-4.0, 1.8, 4.0]),
    ("R Toe0", 22, [-4.3, -4.0, 0.5]),
    // Hangs on the upper arm, in the middle of the lower.
    ("L ForeTwist", 8, [19.25, 2.0, 44.5]),
];

/// The body with names like `Bip01 L Hand`, or `ValveBiped.Bip01_L_Hand`.
/// Every bone is turned in some way of its own.
pub fn person(valve: bool) -> ModelIr {
    let own = |i: usize| Quat::from_axis_angle(Vec3::new(1.0, i as f32, 2.0).normalize(), i as f32);
    let one = |(i, (name, parent, at)): (usize, &(&str, i32, [f32; 3]))| {
        let name = match valve {
            true => format!("ValveBiped.Bip01_{}", name.replace(' ', "_")),
            false => format!("Bip01 {name}"),
        };
        let mut b = bone(&name, *parent, *at, [0.0; 3]);
        b.quat = own(i).to_array();
        if let Ok(p) = usize::try_from(*parent) {
            let up = own(p).inverse();
            b.position = (up * (Vec3::from(*at) - Vec3::from(BODY[p].2))).to_array();
            b.quat = (up * own(i)).to_array();
        }
        b
    };
    let bones: Vec<_> = BODY.iter().enumerate().map(one).collect();
    let bind: Vec<Pose> = bones.iter().map(rest).collect();
    ModelIr {
        animations: vec![crate::model::anim(
            30.0,
            vec![pose::store(&bones, &bind, None); 2],
        )],
        sequences: vec![sequence("idle", 0)],
        bones,
        ..ModelIr::default()
    }
}

/// The number of a bone by the end of its name.
pub fn number(ir: &ModelIr, name: &str) -> usize {
    let name = name.replace(' ', "_");
    let is = |n: &str| n.replace(' ', "_").ends_with(&format!("Bip01_{name}"));
    ir.bones.iter().position(|b| is(&b.name)).unwrap()
}

/// Where a bone is in the bind pose.
pub fn stands(name: &str) -> Vec3 {
    BODY.iter().find(|b| b.0 == name).unwrap().2.into()
}
