use glam::Vec3;
use prybar_gltf::convention::Record;
use prybar_mdl::ir::ModelIr;

/// The lighting origin, when the export did not record it: between the
/// ends of the reference meshes, where studiomdl puts it when a QC does
/// not say.
pub fn center(ir: &mut ModelIr, record: Option<&Record>) {
    if record.is_some_and(|r| r.illum_position.is_some()) {
        return;
    }
    let models = ir.body_parts.iter().flat_map(|p| &p.models);
    let at = models
        .flat_map(|m| &m.vertices)
        .map(|v| Vec3::from_array(v.position));
    let ends = at.fold(None, |ends: Option<(Vec3, Vec3)>, p| {
        let (low, high) = ends.unwrap_or((p, p));
        Some((low.min(p), high.max(p)))
    });
    ir.illum_position = ends.map_or([0.0; 3], |(low, high)| low.midpoint(high).to_array());
}
