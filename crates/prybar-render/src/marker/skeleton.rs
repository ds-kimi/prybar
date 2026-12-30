use glam::Mat4;
use prybar_mdl::ir::{Attachment, ModelIr};
use prybar_scene::pose;

use super::build::at;
use super::{tidy, Kind, Marker};

/// An attachment's transform in model space.
pub fn placed(world: &[Mat4], a: &Attachment) -> Mat4 {
    let bone = usize::try_from(a.bone).ok().and_then(|b| world.get(b));
    bone.copied().unwrap_or(Mat4::IDENTITY) * pose::inverse_bind(&a.local)
}

/// Gives `m` its place relative to `bone`.
pub fn hang(m: &mut Marker, bone: &str, local: Mat4) {
    let [x, y, z] = [0, 1, 2].map(|r| local.row(r).to_array());
    m.bone = Some(bone.to_owned());
    m.local = Some(tidy(local.w_axis.truncate()));
    m.transform = Some([x, y, z]);
}

pub fn attachments(ir: &ModelIr, world: &[Mat4]) -> Vec<Marker> {
    let one = |a: &Attachment| {
        let to_model = placed(world, a);
        let mut m = at(Kind::Attachment, &a.name, to_model.w_axis.truncate());
        let axis = |v: glam::Vec4| tidy(v.truncate().normalize_or_zero());
        m.axes = Some([to_model.x_axis, to_model.y_axis, to_model.z_axis].map(axis));
        let bone = usize::try_from(a.bone).ok().and_then(|b| ir.bones.get(b));
        hang(
            &mut m,
            bone.map_or("", |b| &b.name),
            pose::inverse_bind(&a.local),
        );
        m
    };
    ir.attachments.iter().map(one).collect()
}

pub fn bones(ir: &ModelIr, world: &[Mat4]) -> Vec<Marker> {
    let spot = |i: usize| world.get(i).map(|w| w.w_axis.truncate());
    let one = |(i, b): (usize, &prybar_mdl::ir::Bone)| {
        let mut m = at(Kind::Bone, &b.name, spot(i)?);
        m.parent = pose::parent(b, i).and_then(spot);
        Some(m)
    };
    ir.bones.iter().enumerate().filter_map(one).collect()
}
