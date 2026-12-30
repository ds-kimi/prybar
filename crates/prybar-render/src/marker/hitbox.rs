use glam::Mat4;
use prybar_mdl::ir::ModelIr;

use super::build::{at, boxed};
use super::{Kind, Marker};

/// Named after their bone when the file gives them no name.
pub fn hitboxes(ir: &ModelIr, world: &[Mat4]) -> Vec<Marker> {
    let all = ir.hitbox_sets.iter().flat_map(|s| &s.hitboxes);
    let one = |h: &prybar_mdl::ir::Hitbox| {
        let i = usize::try_from(h.bone).ok();
        let bone = i.and_then(|i| ir.bones.get(i)).map_or("", |b| &b.name);
        let to_model = i.and_then(|i| world.get(i)).copied();
        let name = if h.name.is_empty() { bone } else { &h.name };
        let mut m = at(Kind::Hitbox, name, glam::Vec3::ZERO);
        m.bone = Some(bone.to_owned());
        boxed(m, to_model.unwrap_or(Mat4::IDENTITY), (h.min, h.max))
    };
    all.map(one).collect()
}
