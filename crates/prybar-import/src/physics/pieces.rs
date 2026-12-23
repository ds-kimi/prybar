use std::collections::{HashMap, HashSet};

use glam::Vec3;
use prybar_mdl::ir::Vertex;

use crate::union::Union;

/// Units a piece must reach out of its own plane.
const FLAT: f32 = 1e-3;

pub type Triangle = [[f32; 3]; 3];

/// The loose parts of a mesh. A part closed by itself is one piece even
/// where it touches another. Corners split by sharp normals or UVs leave
/// a part open: open ones are joined where their corners meet.
pub fn split(vertices: &[Vertex], triangles: &[[u32; 3]]) -> Vec<Vec<Triangle>> {
    // Adding zero makes -0 and 0 the same place.
    let key = |i: u32| vertices[i as usize].position.map(|c| (c + 0.0).to_bits());
    let mut places = HashMap::new();
    let mut place = Vec::with_capacity(vertices.len());
    for i in 0..vertices.len() as u32 {
        place.push(*places.entry(key(i)).or_insert(i));
    }
    let mut groups = Union::new(vertices.len());
    for &[a, b, c] in triangles {
        groups.join(a, b);
        groups.join(b, c);
    }
    let open = open(triangles, &place, &mut groups);
    let mut first = HashMap::new();
    for i in 0..vertices.len() as u32 {
        if open.contains(&groups.of(i)) {
            let other = *first.entry(place[i as usize]).or_insert(i);
            groups.join(i, other);
        }
    }
    gathered(vertices, triangles, &mut groups)
}

/// The triangles of each group, in the order the file names them.
fn gathered(vertices: &[Vertex], triangles: &[[u32; 3]], groups: &mut Union) -> Vec<Vec<Triangle>> {
    let mut order = HashMap::new();
    let mut out = Vec::new();
    for t in triangles {
        let next = order.len();
        let at = *order.entry(groups.of(t[0])).or_insert(next);
        out.resize_with(order.len(), Vec::new);
        out[at].push(t.map(|i| vertices[i as usize].position));
    }
    out
}

/// The groups with an edge that no other triangle runs back along.
fn open(triangles: &[[u32; 3]], place: &[u32], groups: &mut Union) -> HashSet<u32> {
    let mut edges = HashSet::new();
    let each = triangles
        .iter()
        .flat_map(|&[a, b, c]| [(a, b), (b, c), (c, a)]);
    for (a, b) in each.clone() {
        edges.insert((groups.of(a), place[a as usize], place[b as usize]));
    }
    let lone = each.filter_map(|(a, b)| {
        let group = groups.of(a);
        let back = (group, place[b as usize], place[a as usize]);
        (!edges.contains(&back)).then_some(group)
    });
    lone.collect()
}

/// Whether all corners lie in one plane: no solid can be made of that.
pub fn flat(piece: &[Triangle]) -> bool {
    let points = || piece.iter().flatten().map(|p| Vec3::from_array(*p));
    let Some(from) = points().next() else {
        return true;
    };
    let normal = |t: &Triangle| {
        let [a, b, c] = t.map(Vec3::from_array);
        (b - a).cross(c - a)
    };
    let largest = piece
        .iter()
        .map(normal)
        .max_by(|a, b| a.length().total_cmp(&b.length()));
    let normal = largest.unwrap_or_default().normalize_or_zero();
    points().all(|p| (p - from).dot(normal).abs() < FLAT)
}
