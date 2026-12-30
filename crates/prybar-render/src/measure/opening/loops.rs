use std::collections::{BTreeMap, HashSet};

use glam::Vec3;

use super::edges::{creases, rims, weld, Edge};
use crate::measure::soup::Soup;

/// Closed outlines as their corners, found two ways: in planes facing
/// `dir`, and along sharp or open edges, which also gives the mouth of
/// a pipe cut at a slant. One outline may come out of both.
pub fn loops(soup: &Soup, dir: Vec3, size: f32) -> Vec<Vec<Vec3>> {
    let (points, tris) = weld(soup, size * 2e-5);
    let level = rims(&points, &tris, (dir, size * 5e-4));
    let mut all = join(&points, level);
    all.extend(join(&points, creases(&points, &tris)));
    all
}

/// The corners of each connected set of edges.
fn join(points: &[Vec3], edges: Vec<Edge>) -> Vec<Vec<Vec3>> {
    let mut group: Vec<usize> = (0..points.len()).collect();
    let mut used = HashSet::new();
    for (a, b) in edges {
        let (ra, rb) = (root(&mut group, a), root(&mut group, b));
        // The lower number leads, whatever order the map gives.
        group[ra.max(rb)] = ra.min(rb);
        used.extend([a, b]);
    }
    let mut used: Vec<usize> = used.into_iter().collect();
    used.sort_unstable();
    let mut out: BTreeMap<usize, Vec<Vec3>> = BTreeMap::new();
    for i in used {
        out.entry(root(&mut group, i)).or_default().push(points[i]);
    }
    out.into_values().collect()
}

fn root(group: &mut [usize], mut i: usize) -> usize {
    while group[i] != i {
        group[i] = group[group[i]];
        i = group[i];
    }
    i
}
