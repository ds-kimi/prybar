use super::Frame;
use crate::fixed::row;
use prybar_mdl::ir::{SubModel, Vec3};
use std::fmt::Write;

/// Only moved vertices are listed, as absolute positions.
pub fn frame(s: &mut String, model: &SubModel, f: &Frame<'_>, facing: fn(Vec3) -> Vec3) {
    let add = |a: Vec3, b: Vec3| facing([a[0] + b[0], a[1] + b[1], a[2] + b[2]]);
    for &(base, flex) in &f.parts {
        for d in &flex.deltas {
            let at = base + usize::from(d.index);
            if let Some(v) = model.vertices.get(at) {
                line(s, at, add(v.position, d.position), add(v.normal, d.normal));
            }
        }
    }
}

pub fn line(s: &mut String, i: usize, position: Vec3, normal: Vec3) {
    let _ = write!(s, "  {i}");
    row(s, &position);
    row(s, &normal);
    s.push('\n');
}
