use super::MOVE;
use crate::gltf::read::Vertex;

/// Blender stores custom normals in 16 bits around the face normals.
const NORMAL: f64 = 0.02;
/// Well under a texel of a 4096 texture.
const UV: f64 = 1e-5;

/// Vertices of `a` with no counterpart in `b`. Not a count comparison:
/// Blender's 16-bit normals round differently per face, so one vertex
/// can come back as two that differ in the fourth decimal.
pub fn strays(a: &[Vertex], b: &[Vertex]) -> usize {
    let mut b = b.to_vec();
    b.sort_by(|p, q| p.at.x.total_cmp(&q.at.x));
    let near = |v: &Vertex| {
        let from = b.partition_point(|o| o.at.x < v.at.x - MOVE);
        let row = b[from..].iter().take_while(|o| o.at.x <= v.at.x + MOVE);
        row.into_iter().any(|o| same(v, o))
    };
    a.iter().filter(|v| !near(v)).count()
}

fn same(a: &Vertex, b: &Vertex) -> bool {
    a.at.distance(b.at) < MOVE
        && a.uv.distance(b.uv) < UV
        && (a.sheet || b.sheet || a.normal.distance(b.normal) < NORMAL)
}
