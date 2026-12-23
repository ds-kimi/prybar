use prybar_export::smd::placed_solids;
use prybar_mdl::ir::{ModelIr, Vec3};

use crate::physics::{flat, Triangle};

/// Units the ends of a piece may be off.
const NEAR: f32 = 0.02;

/// Whether the file's collision is what an export of `like` shows: the
/// same pieces, in any order. One without collision changes nothing.
pub fn same(ir: &ModelIr, like: &ModelIr) -> bool {
    let mut left = pieces(like);
    let own = pieces(ir);
    own.len() == left.len()
        && own.iter().all(|a| {
            let found = left.iter().position(|b| near(a, b));
            found.map(|i| left.swap_remove(i)).is_some()
        })
}

/// Corner count and ends of every piece in model space. Flat ones are
/// left out, as the import does.
fn pieces(ir: &ModelIr) -> Vec<(usize, Vec3, Vec3)> {
    let solids = placed_solids(ir).into_iter().flat_map(|s| s.pieces);
    let one = |piece: Vec<Triangle>| {
        let ends = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        let (low, high) = piece.iter().flatten().fold(ends, |(low, high), p| {
            let pick = |f: fn(f32, f32) -> f32, a: Vec3| [0, 1, 2].map(|c| f(a[c], p[c]));
            (pick(f32::min, low), pick(f32::max, high))
        });
        (piece.len(), low, high)
    };
    solids.filter(|p| !flat(p)).map(one).collect()
}

fn near(a: &(usize, Vec3, Vec3), b: &(usize, Vec3, Vec3)) -> bool {
    let close = |a: Vec3, b: Vec3| a.iter().zip(b).all(|(x, y)| (x - y).abs() < NEAR);
    a.0 == b.0 && close(a.1, b.1) && close(a.2, b.2)
}
