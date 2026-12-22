use super::MOVE;
use crate::gltf::read::Vertex;

/// Blender stores custom normals in 16 bits around the face normals.
const NORMAL: f64 = 0.02;
/// Share of a mesh's vertices that may lose their normal. Blender stores
/// it relative to the faces around the corner, which gives nothing to
/// hold on to where they fold back to back (hair, glasses, coat tails):
/// 0.4% of kleiner's LOD 4, 0.6% of alyx's LOD 6.
pub const BENT: f64 = 0.01;
/// Well under a texel of a 4096 texture.
const UV: f64 = 1e-5;

/// Share of a vertex one bone may gain or lose.
const WEIGHT: f64 = 1e-3;

/// Vertices of `a` with no counterpart in `b`, and those that found one
/// but with another normal. Not a count comparison: Blender's 16-bit
/// normals round differently per face, so one vertex can come back as two
/// that differ in the fourth decimal.
pub fn strays(a: &[Vertex], b: &[Vertex]) -> (usize, usize) {
    let mut b = b.to_vec();
    b.sort_by(|p, q| p.at.x.total_cmp(&q.at.x));
    let (mut lost, mut bent) = (0, 0);
    for v in a {
        let from = b.partition_point(|o| o.at.x < v.at.x - MOVE);
        let row = b[from..].iter().take_while(|o| o.at.x <= v.at.x + MOVE);
        let twins: Vec<_> = row.filter(|o| same(v, o)).collect();
        let kept = |o: &&Vertex| o.normal.distance(v.normal) < NORMAL;
        lost += usize::from(twins.is_empty());
        bent += usize::from(!twins.is_empty() && !twins.iter().any(kept));
    }
    (lost, bent)
}

/// Everything but the normal.
fn same(a: &Vertex, b: &Vertex) -> bool {
    a.at.distance(b.at) < MOVE
        && a.uv.distance(b.uv) < UV
        && each(&a.bones, &b.bones, |x, y| (x - y).abs() < WEIGHT)
        && each(&a.shapes, &b.shapes, |x, y| x.distance(y) < MOVE)
}

/// `close` for every number in either list; one a list lacks is zero.
fn each<T: Copy + Default>(a: &[(usize, T)], b: &[(usize, T)], close: fn(T, T) -> bool) -> bool {
    let get = |list: &[(usize, T)], k: usize| {
        let found = list.iter().find(|(i, _)| *i == k);
        found.map_or_else(T::default, |(_, v)| *v)
    };
    let mut keys = a.iter().chain(b).map(|(k, _)| *k);
    keys.all(|k| close(get(a, k), get(b, k)))
}
