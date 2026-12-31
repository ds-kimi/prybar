use glam::Vec3;
use prybar_mdl::ir::SubModel;

use super::Shape;

/// Neighbours looked at on each side. Bounds the work on a mesh made to be
/// slow; on a real one the search ends long before.
const LOOK: usize = 4096;

/// Vertices only lower levels of detail draw belong to the piece of the
/// nearest one that has a piece.
pub fn fill(m: &SubModel, s: &mut Shape) {
    let at = |i: usize| Vec3::from_array(m.vertices[i].position);
    let ids = 0..s.piece.len();
    let (mut known, lost): (Vec<_>, Vec<_>) = ids.partition(|&i| s.piece[i] != 0);
    let lost = lost.into_iter().filter(|&i| s.mesh[i].is_some());
    known.sort_by(|&a, &b| at(a).x.total_cmp(&at(b).x));
    let near: Vec<(usize, usize)> = lost
        .filter_map(|i| {
            let from = known.partition_point(|&k| at(k).x < at(i).x);
            let right = nearest(known[from..].iter(), at(i), &at);
            let left = nearest(known[..from].iter().rev(), at(i), &at);
            let best = [left, right].into_iter().flatten();
            let best = best.min_by(|a, b| a.0.total_cmp(&b.0))?;
            Some((i, s.piece[best.1]))
        })
        .collect();
    for (i, piece) in near {
        s.piece[i] = piece;
    }
}

/// The nearest of `some`, which go away from `p` along x.
fn nearest<'a>(
    some: impl Iterator<Item = &'a usize>,
    p: Vec3,
    at: &impl Fn(usize) -> Vec3,
) -> Option<(f32, usize)> {
    let mut best: Option<(f32, usize)> = None;
    for &k in some.take(LOOK) {
        let d = at(k) - p;
        if best.is_some_and(|b| d.x * d.x > b.0) {
            break;
        }
        if best.is_none_or(|b| d.length_squared() < b.0) {
            best = Some((d.length_squared(), k));
        }
    }
    best
}
