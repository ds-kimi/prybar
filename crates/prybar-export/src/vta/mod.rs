//! Vertex animation (VTA) files: the flex shapes of one sub-model as
//! absolute vertex positions per frame, frame 0 being the base mesh.

pub(crate) mod frames;
mod shape;

pub use frames::Frame;

use crate::facing;
use crate::smd::{mesh_entries, skeleton::nodes, SmdFile};
use prybar_mdl::ir::SubModel;
use prybar_mdl::ModelIr;
use shape::{frame, line};
use std::collections::HashSet;
use std::fmt::Write;

/// One VTA per sub-model with flexes, named after its reference SMD so a
/// QC `flexfile` line can point at both.
pub fn vta_files(ir: &ModelIr) -> Vec<SmdFile> {
    mesh_entries(ir, &mut HashSet::new())
        .into_iter()
        .filter(|(m, lod, _)| *lod == 0 && m.meshes.iter().any(|x| !x.flexes.is_empty()))
        .map(|(model, _, name)| SmdFile {
            name: format!("{}.vta", name.trim_end_matches(".smd")),
            text: vta(ir, model),
        })
        .collect()
}

pub fn vta(ir: &ModelIr, model: &SubModel) -> String {
    vta_of(ir, model, &frames::frames(ir, model))
}

/// A VTA whose frames past 0 are `frames`, for a QC that numbers them
/// already.
pub fn vta_of(ir: &ModelIr, model: &SubModel, frames: &[Frame<'_>]) -> String {
    let mut s = String::from("version 1\n");
    nodes(&mut s, &ir.bones);
    s.push_str("skeleton\ntime 0 # basis shape key\n");
    for (i, f) in frames.iter().enumerate() {
        let _ = writeln!(s, "time {} # {}", i + 1, f.label);
    }
    s.push_str("end\nvertexanimation\ntime 0 # basis shape key\n");
    let facing = facing::of_mesh(ir);
    for (i, v) in model.vertices.iter().enumerate() {
        line(&mut s, i, facing(v.position), facing(v.normal));
    }
    for (i, f) in frames.iter().enumerate() {
        let _ = writeln!(s, "time {} # {}", i + 1, f.label);
        frame(&mut s, model, f, facing);
    }
    s.push_str("end\n");
    s
}
