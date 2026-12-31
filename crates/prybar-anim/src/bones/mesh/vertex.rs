use glam::DVec3;
use prybar_mdl::ir::{ModelIr, SubModel, Vertex};

/// The material of `mesh` in the first skin.
pub fn material<'a>(ir: &'a ModelIr, model: &SubModel, mesh: Option<usize>) -> Option<&'a str> {
    let slot = usize::try_from(model.meshes.get(mesh?)?.material).ok()?;
    let skin = ir.skins.first().and_then(|row| row.get(slot));
    let index = skin.map_or(slot, |&m| usize::from(m));
    ir.materials.get(index).map(|m| m.name.as_str())
}

/// Where a vertex is; a broken one is in the middle.
pub fn place(v: &Vertex) -> DVec3 {
    let p = glam::Vec3::from_array(v.position);
    match p.is_finite() && p.abs().max_element() < 1e7 {
        true => p.as_dvec3(),
        false => DVec3::ZERO,
    }
}
