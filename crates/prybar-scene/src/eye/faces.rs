use glam::Vec3;
use prybar_mdl::ir::{ModelIr, SubModel};

use super::lens::Lens;

/// A corner of a triangle of an eye.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
    /// The mesh's own UV.
    pub uv: [f32; 2],
    /// Where the iris texture is projected there.
    pub iris: [f32; 2],
}

/// The triangles of every eye drawn with model material `material`, in
/// any skin. Empty when no eyeball has it.
pub fn faces(ir: &ModelIr, material: usize) -> Vec<[Corner; 3]> {
    let mut out = Vec::new();
    for model in ir.body_parts.iter().flat_map(|p| &p.models) {
        for (i, mesh) in model.meshes.iter().enumerate() {
            let eye = model.eyeballs.iter().find(|e| e.texture == mesh.material);
            if let Some(eye) = eye.filter(|_| shows(ir, mesh.material, material)) {
                let triangles = triangles(model, i);
                let lens = Lens::new(ir, eye, middle(&triangles));
                let lens = lens.into_iter();
                out.extend(lens.flat_map(|l| {
                    let corner = move |(p, uv)| Corner { uv, iris: l.at(p) };
                    triangles.iter().map(move |t| t.map(corner))
                }));
            }
        }
    }
    out
}

/// Whether skin slot `slot` is ever drawn with `material`.
fn shows(ir: &ModelIr, slot: i32, material: usize) -> bool {
    let slot = usize::try_from(slot).unwrap_or(0);
    let mut rows = ir.skins.iter().filter_map(|row| row.get(slot));
    slot == material || rows.any(|&m| usize::from(m) == material)
}

/// Position and UV of the corners of mesh `mesh`, at LOD 0: the lower
/// ones use a part of its vertices.
fn triangles(model: &SubModel, mesh: usize) -> Vec<[(Vec3, [f32; 2]); 3]> {
    let found = model.lods.first().and_then(|l| l.meshes.get(mesh));
    let corner = |i: u32| {
        let v = model.vertices.get(i as usize)?;
        Some((Vec3::from_array(v.position), v.uv))
    };
    let all = found.into_iter().flat_map(|m| &m.triangles);
    all.filter_map(|t| Some([corner(t[0])?, corner(t[1])?, corner(t[2])?]))
        .collect()
}

fn middle(triangles: &[[(Vec3, [f32; 2]); 3]]) -> Vec3 {
    let sum: Vec3 = triangles.iter().flatten().map(|c| c.0).sum();
    sum / (triangles.len() * 3).max(1) as f32
}
