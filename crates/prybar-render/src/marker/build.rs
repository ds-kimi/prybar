use glam::{Mat4, Vec3};
use prybar_mdl::ir::ModelIr;

use super::{hitbox, skeleton, tidy, Kind, Marker};

/// A bare position.
pub fn at(kind: Kind, name: &str, p: Vec3) -> Marker {
    Marker {
        id: 0,
        name: name.to_owned(),
        kind,
        position: tidy(p),
        bone: None,
        local: None,
        axes: None,
        size: None,
        qc: None,
        transform: None,
        corners: None,
        parent: None,
    }
}

/// Every position of one kind the model has.
pub fn of_kind(ir: &ModelIr, world: &[Mat4], kind: Kind) -> Vec<Marker> {
    match kind {
        Kind::Mark => Vec::new(),
        Kind::Attachment => skeleton::attachments(ir, world),
        Kind::Bone => skeleton::bones(ir, world),
        Kind::Hitbox => hitbox::hitboxes(ir, world),
        Kind::Hull => {
            let ends = (ir.hull_min, ir.hull_max);
            vec![boxed(at(kind, "hull", Vec3::ZERO), Mat4::IDENTITY, ends)]
        }
        Kind::Origin => {
            let mut m = at(kind, "origin", Vec3::ZERO);
            m.axes = Some([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
            vec![m]
        }
        Kind::Eye => vec![at(kind, "eye", ir.eye_position.into())],
        Kind::Illum => vec![at(kind, "illum", ir.illum_position.into())],
    }
}

/// `m` as the box between two corners in the space of `to_model`.
pub fn boxed(mut m: Marker, to_model: Mat4, (min, max): ([f32; 3], [f32; 3])) -> Marker {
    let (lo, hi) = (Vec3::from(min), Vec3::from(max));
    let corner = |i: usize| {
        let pick = |b: usize, a: f32, c: f32| if i >> b & 1 == 1 { c } else { a };
        Vec3::new(
            pick(0, lo.x, hi.x),
            pick(1, lo.y, hi.y),
            pick(2, lo.z, hi.z),
        )
    };
    let mid = (lo + hi) * 0.5;
    m.position = tidy(to_model.transform_point3(mid));
    m.local = m.bone.is_some().then(|| tidy(mid));
    m.size = Some(tidy(hi - lo));
    m.corners = Some(std::array::from_fn(|i| {
        to_model.transform_point3(corner(i))
    }));
    m
}
