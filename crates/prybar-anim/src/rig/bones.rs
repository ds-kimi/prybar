use glam::DVec3;
use prybar_mdl::ir::ModelIr;
use prybar_scene::pose;
use serde::Serialize;

use super::{name, shape, short, Role, Side};
use crate::math::Rigid;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BoneInfo {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Where it is in the model.
    pub at: [f64; 3],
    pub axes: Axes,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<Role>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub side: Option<Side>,
    /// The role comes from the shape of the skeleton, not from a name.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub guessed: bool,
    /// The engine moves it: keys on it do nothing in the game.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub procedural: bool,
}

/// Where the bone's own axes point in the model.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Axes {
    pub x: [f64; 3],
    pub y: [f64; 3],
    pub z: [f64; 3],
}

pub fn all(ir: &ModelIr, parents: &[Option<usize>], stand: Option<(usize, f32)>) -> Vec<BoneInfo> {
    let locals = stand.and_then(|(seq, frame)| pose::sample(ir, seq, frame));
    let world = place(ir, &locals.unwrap_or_default());
    let one = |(i, b): (usize, &prybar_mdl::ir::Bone)| {
        let (role, side) = name::read(&b.name, !parents.contains(&Some(i)));
        let axis = |v: DVec3| short(world[i].rot * v);
        BoneInfo {
            name: b.name.clone(),
            parent: parents[i].map(|p| ir.bones[p].name.clone()),
            at: short(world[i].pos),
            axes: Axes {
                x: axis(DVec3::X),
                y: axis(DVec3::Y),
                z: axis(DVec3::Z),
            },
            role,
            side,
            guessed: false,
            procedural: b.procedural.is_some(),
        }
    };
    let mut out: Vec<BoneInfo> = ir.bones.iter().enumerate().map(one).collect();
    shape::guess(&mut out, parents);
    out
}

/// Every bone in the model; the bind pose for those `locals` lacks.
pub fn place(ir: &ModelIr, locals: &[prybar_mdl::ir::Pose]) -> Vec<Rigid> {
    let mut out: Vec<Rigid> = Vec::with_capacity(ir.bones.len());
    for (i, b) in ir.bones.iter().enumerate() {
        let bind = prybar_mdl::ir::Pose {
            position: b.position,
            quat: b.quat,
        };
        let own = Rigid::from(locals.get(i).copied().unwrap_or(bind));
        let above = pose::parent(b, i).map(|p| out[p]);
        out.push(above.unwrap_or(Rigid::IDENTITY).then(own));
    }
    out
}
