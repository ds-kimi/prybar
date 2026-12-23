use std::collections::HashMap;

use prybar_mdl::ir::Vertex;

/// Units and texture coordinates a vertex may be off and be the same.
const NEAR: f32 = 1e-2;
const NEAR_UV: f32 = 1e-4;
/// Many times [`NEAR`], so most places touch one cell, and still small
/// next to the triangles of a face.
const CELL: f32 = 0.1;
/// Vertices compared per cell; only a hostile file stacks more.
const MAX_TRIES: usize = 256;

/// Finds the vertices of one model in another by place and texture
/// coordinates: every exporter numbers and splits them its own way.
pub struct Twins<'a> {
    vertices: &'a [Vertex],
    cells: HashMap<[i64; 3], Vec<u32>>,
}

impl<'a> Twins<'a> {
    pub fn new(vertices: &'a [Vertex]) -> Self {
        let mut cells: HashMap<_, Vec<u32>> = HashMap::new();
        for (v, i) in vertices.iter().zip(0..) {
            cells.entry(cell(v, [0.0; 3])).or_default().push(i);
        }
        Twins { vertices, cells }
    }

    pub fn of(&self, v: &Vertex) -> Vec<u32> {
        let corner = |n: usize| [0, 1, 2].map(|c| if n >> c & 1 == 0 { -NEAR } else { NEAR });
        let mut cells: Vec<_> = (0..8).map(|n| cell(v, corner(n))).collect();
        cells.sort_unstable();
        cells.dedup();
        let found = cells.iter().filter_map(|c| self.cells.get(c));
        let found = found.flat_map(|c| c.iter().take(MAX_TRIES)).copied();
        found
            .filter(|&i| same(&self.vertices[i as usize], v))
            .collect()
    }
}

fn cell(v: &Vertex, shift: [f32; 3]) -> [i64; 3] {
    [0, 1, 2].map(|c| ((v.position[c] + shift[c]) / CELL).floor() as i64)
}

fn same(a: &Vertex, b: &Vertex) -> bool {
    let near = |a: &[f32], b: &[f32], by: f32| a.iter().zip(b).all(|(x, y)| (x - y).abs() <= by);
    near(&a.position, &b.position, NEAR) && near(&a.uv, &b.uv, NEAR_UV)
}
