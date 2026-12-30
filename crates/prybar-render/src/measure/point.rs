use glam::{Mat4, Vec3};
use prybar_mdl::ir::ModelIr;
use serde::Serialize;

use super::closest::closest;
use super::soup::Soup;
use crate::marker::{self, tidy, Kind, Mark, Marker};

/// One of the caller's points against the model.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PointReport {
    #[serde(flatten)]
    pub marker: Marker,
    /// The closest spot of the surface. The middle of an opening is its
    /// radius away from it.
    pub nearest: Option<Nearest>,
    /// From the model's attachment of the same name to this point.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_attachment: Option<Offset>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Nearest {
    pub position: [f32; 3],
    pub distance: f32,
    pub material: String,
    pub bone: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Offset {
    pub position: [f32; 3],
    pub offset: [f32; 3],
    pub distance: f32,
}

/// Without a bone of its own a point goes on the one its attachment is
/// on now, or else the one that moves the nearest surface.
pub fn check(
    ir: &ModelIr,
    world: &[Mat4],
    soup: &Soup,
    (id, m): (usize, &Mark),
) -> Result<PointReport, String> {
    let p = Vec3::from(m.position);
    let nearest = nearest(soup, p);
    let show = [Kind::Attachment];
    let (all, ..) = marker::resolve(ir, world, (&show, &[], None))?;
    let old = all
        .into_iter()
        .find(|a| a.name.eq_ignore_ascii_case(&m.name));
    let bone = m.bone.clone().or_else(|| old.as_ref()?.bone.clone());
    let bone = bone.or_else(|| Some(nearest.as_ref()?.bone.clone()));
    let mark = Mark {
        bone: bone.filter(|b| !b.is_empty()),
        ..m.clone()
    };
    let (marks, ..) = marker::resolve(ir, world, (&[], &[mark], None))?;
    let mut marker = marks.into_iter().next().ok_or("Point: no position")?;
    marker.id = id;
    let from_attachment = old.map(|a| offset(a.position, p));
    Ok(PointReport {
        marker,
        nearest,
        from_attachment,
    })
}

fn offset(position: [f32; 3], to: Vec3) -> Offset {
    let d = to - Vec3::from(position);
    Offset {
        position,
        offset: tidy(d),
        distance: tidy(Vec3::splat(d.length()))[0],
    }
}

pub fn nearest(soup: &Soup, p: Vec3) -> Option<Nearest> {
    let each = soup.tris.iter().map(|t| (closest(t.p, p), t));
    let (at, t) = each.min_by(|a, b| {
        let d = |v: Vec3| v.distance_squared(p);
        d(a.0).total_cmp(&d(b.0))
    })?;
    Some(Nearest {
        position: tidy(at),
        distance: tidy(Vec3::splat(at.distance(p)))[0],
        material: t.material.to_owned(),
        bone: t.bone.to_owned(),
    })
}
