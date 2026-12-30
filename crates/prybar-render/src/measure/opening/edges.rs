use std::collections::{HashMap, HashSet};

use glam::Vec3;

use crate::measure::soup::Soup;

/// An edge between two welded corners, the lower first.
pub type Edge = (usize, usize);

/// Cosine of the angle two faces meet at (180 degrees is flat) above
/// which their edge is sharp: 145 degrees, past what the sides of a
/// tube with ten or more of them make.
const SHARP: f32 = -0.82;

/// The edges level within `slack` that are not inside a flat plate: in
/// one, every inner edge has a triangle on both sides, so those with
/// one or none are the outline and the rim of each hole.
pub fn rims(points: &[Vec3], tris: &HashSet<[usize; 3]>, (dir, slack): (Vec3, f32)) -> Vec<Edge> {
    let flat = |a: usize, b: usize| (points[a] - points[b]).dot(dir).abs() <= slack;
    let mut edges: HashMap<Edge, u32> = HashMap::new();
    for &[a, b, c] in tris {
        let level = flat(a, b) && flat(b, c) && flat(c, a);
        for (a, b) in [(a, b), (b, c), (a, c)] {
            if flat(a, b) {
                *edges.entry((a, b)).or_default() += u32::from(level);
            }
        }
    }
    let rim = edges.into_iter().filter(|(_, n)| *n < 2);
    rim.map(|(e, _)| e).collect()
}

/// The edges with a face on one side only, or where two meet sharply.
pub fn creases(points: &[Vec3], tris: &HashSet<[usize; 3]>) -> Vec<Edge> {
    let mut edges: HashMap<Edge, Vec<usize>> = HashMap::new();
    for &[a, b, c] in tris {
        for (e, other) in [((a, b), c), ((b, c), a), ((a, c), b)] {
            edges.entry(e).or_default().push(other);
        }
    }
    let sharp = |(e, others): &(Edge, Vec<usize>)| {
        let [c, d] = others[..] else {
            return true;
        };
        let along = (points[e.1] - points[e.0]).normalize_or_zero();
        let away = |i: usize| {
            let v = points[i] - points[e.0];
            (v - along * v.dot(along)).normalize_or_zero()
        };
        away(c).dot(away(d)) > SHARP
    };
    edges.into_iter().filter(sharp).map(|(e, _)| e).collect()
}

/// Corners at one place count as one (texture seams split them), and a
/// triangle listed twice counts once.
pub fn weld(soup: &Soup, grain: f32) -> (Vec<Vec3>, HashSet<[usize; 3]>) {
    let mut points = Vec::new();
    let mut at: HashMap<[i64; 3], usize> = HashMap::new();
    let mut tris = HashSet::new();
    for t in &soup.tris {
        let mut ids = t.p.map(|p| {
            let key = p.to_array().map(|c| (c / grain).round() as i64);
            *at.entry(key).or_insert_with(|| {
                points.push(p);
                points.len() - 1
            })
        });
        ids.sort_unstable();
        if ids[0] != ids[1] && ids[1] != ids[2] {
            tris.insert(ids);
        }
    }
    (points, tris)
}
