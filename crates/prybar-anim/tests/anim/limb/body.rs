use glam::Vec3;
use prybar_anim::{bake, Baked, Spec};
use prybar_mdl::ir::{ModelIr, Pose};
use prybar_scene::pose;

use crate::model::{anim, bone, rest, sequence};

pub const GUN: usize = 0;
pub const LEFT: [usize; 3] = [2, 3, 4];
pub const RIGHT: [usize; 3] = [6, 7, 8];
pub const TWIST: [usize; 2] = [9, 10];
pub const FINGER: [usize; 2] = [11, 12];

/// A loose gun and mag, two arms, two bones on the left forearm
/// that share its turn but hang on the upper arm, and a jointed finger.
/// `idle` is still, `grip` closes the finger over 5 frames at 10 fps.
pub fn body() -> ModelIr {
    let mut ir = ModelIr {
        bones: bones(),
        ..ModelIr::default()
    };
    let bind: Vec<Pose> = ir.bones.iter().map(rest).collect();
    let grip = |f: usize| {
        let mut p = bind.clone();
        let turn = glam::Quat::from_rotation_z(f as f32 * 0.3);
        FINGER.iter().for_each(|&i| p[i].quat = turn.to_array());
        pose::store(&ir.bones, &p, None)
    };
    let idle = vec![pose::store(&ir.bones, &bind, None); 2];
    let grip = (0..5).map(grip).collect();
    ir.animations = vec![anim(30.0, idle), anim(10.0, grip)];
    ir.sequences = vec![sequence("idle", 0), sequence("grip", 1)];
    ir
}

fn bones() -> Vec<prybar_mdl::ir::Bone> {
    vec![
        bone("gun", -1, [0.0, -12.0, 0.0], [0.1, 0.2, 0.3]),
        bone("mag", -1, [0.0, -12.0, -2.0], [0.0, 0.0, 0.3]),
        bone("L UpperArm", -1, [7.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        bone("L Forearm", 2, [10.0, 0.0, 0.0], [0.0, 0.0, -1.2]),
        bone("L Hand", 3, [9.0, 0.0, 0.0], [0.2, 0.1, 0.0]),
        bone("other", -1, [0.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
        bone("R UpperArm", -1, [-7.0, 0.0, 0.0], [0.0, 0.0, -2.1]),
        bone("R Forearm", 6, [10.0, 0.0, 0.0], [0.0, 0.0, 1.2]),
        bone("R Hand", 7, [9.0, 0.0, 0.0], [0.0, 0.3, 0.0]),
        bone("L ForeTwist", 2, [10.0, 0.0, 0.0], [0.0, 0.0, -1.2]),
        bone("L ForeTwist1", 9, [4.5, 0.0, 0.0], [0.0, 0.0, 0.0]),
        bone("L Finger1", 4, [3.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
        bone("L Finger11", 11, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
        bone("L Finger12", 12, [1.0, 0.0, 0.0], [0.0, 0.0, 0.0]),
    ]
}

pub fn made(ir: &ModelIr, body: &str) -> Result<Baked, String> {
    let json = format!("{{\"v\": 1, \"name\": \"test\", {body}}}");
    let spec = Spec::parse(json.as_bytes()).map_err(|e| e.to_string())?;
    bake(ir, &spec).map_err(|e| e.to_string())
}

/// Bone `i` in the model, for each frame.
pub fn path(ir: &ModelIr, b: &Baked, i: usize) -> Vec<(Vec3, glam::Quat)> {
    let one = |f: &Vec<Pose>| {
        let (_, quat, pos) = pose::compose(&ir.bones, f)[i].to_scale_rotation_translation();
        (pos, quat)
    };
    b.frames.iter().map(one).collect()
}
