use prybar_mdl::ir::ModelIr;
use prybar_scene::flex;
use prybar_scene::mesh::{Scene, STRIDE};
use serde_json::{json, Value};

use crate::buffer::Builder;
use crate::geometry::unit;

/// Reused buffers for computing one desc's shape at a time.
pub struct Shapes<'a> {
    ir: &'a ModelIr,
    base: &'a Scene,
    weights: Vec<f32>,
    out: Vec<f32>,
}

impl<'a> Shapes<'a> {
    pub fn new(ir: &'a ModelIr, base: &'a Scene, count: usize) -> Self {
        Shapes {
            ir,
            base,
            weights: vec![0.0; count],
            out: Vec::new(),
        }
    }

    /// The POSITION and NORMAL deltas of desc `d` at 1 over `verts`
    /// vertices. A desc that is not `moved`, or that moves nothing,
    /// gets data-less zero accessors.
    pub fn target(&mut self, d: usize, moved: bool, verts: usize, buf: &mut Builder) -> Value {
        let mut changed = (Vec::new(), Vec::new(), Vec::new());
        if moved && d < self.weights.len() {
            self.weights[d] = 1.0;
            flex::apply(self.base, self.ir, &self.weights, &mut self.out);
            self.weights[d] = 0.0;
            changed = diff(&self.base.vertices, &self.out);
        }
        let (at, pos, nrm) = changed;
        if at.is_empty() {
            return json!({ "POSITION": buf.zeros(verts, true), "NORMAL": buf.zeros(verts, false) });
        }
        json!({
            "POSITION": buf.sparse(verts, &at, &pos, true),
            "NORMAL": buf.sparse(verts, &at, &nrm, false),
        })
    }
}

/// Vertices that differ between `base` and `moved`, with their position
/// and normal deltas. Indices past `u32` cannot be addressed by glTF
/// and are left out (a mesh that large is capped long before).
fn diff(base: &[f32], moved: &[f32]) -> (Vec<u32>, Vec<f32>, Vec<f32>) {
    let (mut at, mut pos, mut nrm) = (Vec::new(), Vec::new(), Vec::new());
    let pairs = base
        .as_chunks::<STRIDE>()
        .0
        .iter()
        .zip(moved.as_chunks::<STRIDE>().0);
    for (i, (a, b)) in pairs.enumerate() {
        let dp = [0, 1, 2].map(|c| b[c] - a[c]);
        // Against the normals the base accessor holds (cleaned to unit
        // length), so base + delta is the flexed normal.
        let (na, nb) = (unit(&a[3..6]), unit(&b[3..6]));
        let dn = [0, 1, 2].map(|c| nb[c] - na[c]);
        let ok = dp.iter().chain(&dn).all(|x| x.is_finite());
        let moves = dp.iter().chain(&dn).any(|&x| x != 0.0);
        let Ok(index) = u32::try_from(i) else {
            break;
        };
        if ok && moves {
            at.push(index);
            pos.extend(dp);
            nrm.extend(dn);
        }
    }
    (at, pos, nrm)
}
