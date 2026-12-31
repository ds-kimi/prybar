//! What the mesh is made of, by vertex.

mod near;
mod pieces;
mod take;
mod vertex;
mod weld;

pub use pieces::{pieces, Piece};
pub use take::{taken, At};
pub use vertex::place;

use prybar_mdl::ir::{ModelIr, SubModel};
use std::cmp::Reverse;
use std::collections::HashMap;

/// The mesh of one choice of a body part, by vertex.
pub struct Shape {
    pub part: usize,
    pub model: usize,
    /// Number of the connected piece, from 1; 0 for one nothing draws.
    pub piece: Vec<usize>,
    /// The mesh that draws it, which has the material.
    pub mesh: Vec<Option<usize>>,
}

pub struct Shapes {
    pub all: Vec<Shape>,
    /// Triangles of each piece: `[0]` is piece 1.
    pub triangles: Vec<usize>,
}

impl Shapes {
    /// The biggest piece is 1; the same model always gives the same
    /// numbers.
    pub fn new(ir: &ModelIr) -> Self {
        let parts = ir.body_parts.iter().enumerate();
        let mut all: Vec<Shape> = parts
            .flat_map(|(part, p)| {
                let one = move |(model, m)| Shape {
                    part,
                    model,
                    piece: weld::roots(m),
                    mesh: weld::meshes(m),
                };
                p.models.iter().enumerate().map(one)
            })
            .collect();
        let mut found: Vec<_> = (0..).zip(&all).flat_map(|(i, s)| sizes(ir, i, s)).collect();
        found.sort_unstable();
        let ids = (1..).zip(&found).map(|(id, f)| ((f.1, f.2), id));
        let ids: HashMap<(usize, usize), usize> = ids.collect();
        for (i, s) in all.iter_mut().enumerate() {
            for root in &mut s.piece {
                *root = ids.get(&(i, *root)).copied().unwrap_or(0);
            }
            near::fill(&ir.body_parts[s.part].models[s.model], s);
        }
        let triangles = found.into_iter().map(|f| f.0 .0).collect();
        Shapes { all, triangles }
    }
}

/// Triangles, shape and root of every piece of shape `i`.
fn sizes(ir: &ModelIr, i: usize, s: &Shape) -> Vec<(Reverse<usize>, usize, usize)> {
    let mut size = vec![0; s.piece.len()];
    for t in drawn(&ir.body_parts[s.part].models[s.model], 0) {
        size[s.piece[t[0]]] += 1;
    }
    let some = size.into_iter().enumerate().filter(|s| s.1 > 0);
    some.map(|(root, n)| (Reverse(n), i, root)).collect()
}

/// The triangles of level `lod` whose corners exist.
pub fn drawn(m: &SubModel, lod: usize) -> impl Iterator<Item = [usize; 3]> + '_ {
    let meshes = m.lods.get(lod).into_iter().flat_map(|l| &l.meshes);
    let all = meshes.flat_map(|g| &g.triangles);
    let corners = all.map(|t| t.map(|i| i as usize));
    corners.filter(|t| t.iter().all(|&i| i < m.vertices.len()))
}
