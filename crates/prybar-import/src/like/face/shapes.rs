use std::collections::HashMap;

use prybar_mdl::ir::{Flex, SubModel, Vec3};
use prybar_scene::flex::ramp;

/// What each flex adds to each vertex of a model when it goes from 0 to
/// 1: all a glTF shape key can say. By flex and vertex.
pub type Shapes = HashMap<(i32, u32), Vec3>;

pub fn of(model: &SubModel) -> Shapes {
    let mut out = Shapes::new();
    for mesh in &model.meshes {
        let base = u32::try_from(mesh.vertex_offset).unwrap_or(0);
        for flex in &mesh.flexes {
            for d in &flex.deltas {
                let vertex = base.saturating_add(d.index.into());
                for (desc, part) in parts(flex, d.side) {
                    let sum = out.entry((desc, vertex)).or_default();
                    *sum = [0, 1, 2].map(|c| sum[c] + d.position[c] * part);
                }
            }
        }
    }
    out.retain(|_, moved| moved.iter().any(|c| c.abs() > 1e-4));
    out
}

/// How much of `flex` each of its descs switches on for a vertex on
/// `side`.
fn parts(flex: &Flex, side: u8) -> impl Iterator<Item = (i32, f32)> {
    let full = ramp(flex.targets, 1.0) - ramp(flex.targets, 0.0);
    let right = match flex.partner {
        p if p > 0 => f32::from(side) / 255.0,
        _ => 0.0,
    };
    let both = [
        (flex.desc, full * (1.0 - right)),
        (flex.partner, full * right),
    ];
    both.into_iter().filter(|(_, part)| *part != 0.0)
}
