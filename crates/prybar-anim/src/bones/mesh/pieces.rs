use glam::DVec3;
use prybar_mdl::ir::ModelIr;
use serde::Serialize;

use super::vertex::{material, place};
use super::Shapes;
use crate::rig::short;

/// A part of the mesh that hangs together.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Piece {
    /// What `take` calls it. The biggest is 1.
    pub id: usize,
    /// Body part and choice it is in, by number and by name.
    #[serde(skip)]
    pub place: (usize, usize),
    pub part: String,
    pub model: String,
    pub materials: Vec<String>,
    pub triangles: usize,
    /// The box around it, in the model.
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Piece {
    fn new(id: usize, ir: &ModelIr, place: (usize, usize), triangles: usize) -> Self {
        let part = &ir.body_parts[place.0];
        Piece {
            id,
            place,
            part: part.name.clone(),
            model: part.models[place.1].name.clone(),
            materials: Vec::new(),
            triangles,
            min: [f64::INFINITY; 3],
            max: [f64::NEG_INFINITY; 3],
        }
    }

    fn holds(&mut self, at: DVec3, material: &str) {
        self.min = DVec3::from(self.min).min(at).to_array();
        self.max = DVec3::from(self.max).max(at).to_array();
        if !self.materials.iter().any(|m| m == material) {
            self.materials.push(material.to_owned());
        }
    }
}

/// The `most` biggest connected pieces of `ir`, and how many there are.
pub fn pieces(ir: &ModelIr, most: usize) -> (Vec<Piece>, usize) {
    let shapes = Shapes::new(ir);
    let count = shapes.triangles.len();
    let mut out: Vec<Option<Piece>> = vec![None; count.min(most)];
    for s in &shapes.all {
        let model = &ir.body_parts[s.part].models[s.model];
        for (v, &id) in s.piece.iter().enumerate() {
            let Some(slot) = id.checked_sub(1).and_then(|i| out.get_mut(i)) else {
                continue;
            };
            let new = || Piece::new(id, ir, (s.part, s.model), shapes.triangles[id - 1]);
            let piece = slot.get_or_insert_with(new);
            let material = material(ir, model, s.mesh[v]).unwrap_or_default();
            piece.holds(place(&model.vertices[v]), material);
        }
    }
    let tidy = |p: Piece| Piece {
        min: short(p.min.into()),
        max: short(p.max.into()),
        ..p
    };
    (out.into_iter().flatten().map(tidy).collect(), count)
}
