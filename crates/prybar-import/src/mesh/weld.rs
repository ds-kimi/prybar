use std::collections::HashMap;

use prybar_mdl::ir::Vertex;

use crate::flex::{self, Move};

/// Source units, normal components and weight shares that count as the
/// same. Blender stores normals in 16 bits per corner, so one vertex can
/// come back as copies that differ in the fourth decimal.
const NEAR: f32 = 1e-3;
/// Well under a texel of a 4096 texture.
const NEAR_UV: f32 = 1e-5;
/// Cells this wide keep nearly every search to one cell.
const CELL: f64 = 0.064;
/// Candidates compared per cell. A hostile file could stack every vertex
/// in one place; missing a match there only leaves a copy.
const MAX_TRIES: usize = 64;

/// The vertices of one material, equal ones merged.
#[derive(Default)]
pub struct Welder {
    pub vertices: Vec<Vertex>,
    /// What the flexes add to each.
    pub moves: Vec<Vec<Move>>,
    /// Keeps the vertices apart as the file has them.
    pub apart: bool,
    pub cells: HashMap<[i64; 3], Vec<u32>>,
}

impl Welder {
    /// The index of `v` or of a vertex like it. The first copy is kept
    /// as it is, so nothing drifts.
    pub fn add(&mut self, v: Vertex, moves: Vec<Move>) -> u32 {
        if self.apart {
            return self.push(v, moves);
        }
        let (low, high) = (cell(&v, -NEAR), cell(&v, NEAR));
        for corner in 0..8 {
            let pick = |c: usize| {
                if corner >> c & 1 == 0 {
                    low[c]
                } else {
                    high[c]
                }
            };
            // Where low and high agree the other corners repeat this one.
            if (0..3).any(|c| corner >> c & 1 == 1 && low[c] == high[c]) {
                continue;
            }
            let found = self.cells.get(&[0, 1, 2].map(pick));
            let mut recent = found.into_iter().flatten().rev().take(MAX_TRIES);
            let like =
                |i: usize| same(&self.vertices[i], &v) && flex::same(&self.moves[i], &moves, NEAR);
            if let Some(&i) = recent.find(|&&i| like(i as usize)) {
                return i;
            }
        }
        self.push(v, moves)
    }

    fn push(&mut self, v: Vertex, moves: Vec<Move>) -> u32 {
        let index = self.vertices.len() as u32;
        self.cells.entry(cell(&v, 0.0)).or_default().push(index);
        self.vertices.push(v);
        self.moves.push(moves);
        index
    }
}

fn cell(v: &Vertex, shift: f32) -> [i64; 3] {
    let at = |c: f32| f64::from(c) + f64::from(shift);
    v.position.map(|c| (at(c) / CELL).floor() as i64)
}

fn same(a: &Vertex, b: &Vertex) -> bool {
    let near = |a: &[f32], b: &[f32], by: f32| a.iter().zip(b).all(|(x, y)| (x - y).abs() <= by);
    let mut bones = a.weights.iter().zip(&b.weights);
    near(&a.position, &b.position, NEAR)
        && near(&a.normal, &b.normal, NEAR)
        && near(&a.uv, &b.uv, NEAR_UV)
        && a.weights.len() == b.weights.len()
        && bones.all(|(x, y)| x.0 == y.0 && (x.1 - y.1).abs() <= NEAR)
}
