use std::collections::HashSet;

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

struct Piece {
    ends: (Vec3, Vec3),
    corners: Vec<Triangle>,
}

/// Ends and corners of every piece in model space. Flat ones are
/// left out, as the import does.
fn pieces(ir: &ModelIr) -> Vec<Piece> {
    let solids = placed_solids(ir).into_iter().flat_map(|s| s.pieces);
    let one = |piece: Vec<Triangle>| {
        let ends = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        let (low, high) = piece.iter().flatten().fold(ends, |(low, high), p| {
            let pick = |f: fn(f32, f32) -> f32, a: Vec3| [0, 1, 2].map(|c| f(a[c], p[c]));
            (pick(f32::min, low), pick(f32::max, high))
        });
        Piece {
            ends: (low, high),
            corners: piece,
        }
    };
    solids.filter(|p| !flat(p)).map(one).collect()
}

fn near(a: &Piece, b: &Piece) -> bool {
    let close = |a: Vec3, b: Vec3| a.iter().zip(b).all(|(x, y)| (x - y).abs() < NEAR);
    a.corners.len() == b.corners.len()
        && close(a.ends.0, b.ends.0)
        && close(a.ends.1, b.ends.1)
        && within(&a.corners, &b.corners)
        && within(&b.corners, &a.corners)
}

/// Whether each corner of `a` is one of `b`'s, by the cells around those.
fn within(a: &[Triangle], b: &[Triangle]) -> bool {
    let cell = |p: &Vec3| p.map(|c| (c / (2.0 * NEAR)).floor() as i64);
    let shift = |n: usize| [0, 1, 2].map(|c| if n >> c & 1 == 0 { -NEAR } else { NEAR });
    let mut cells = HashSet::new();
    for p in b.iter().flatten() {
        let around = (0..8).map(shift);
        cells.extend(around.map(|s| cell(&[0, 1, 2].map(|c| p[c] + s[c]))));
    }
    a.iter().flatten().all(|p| cells.contains(&cell(p)))
}
