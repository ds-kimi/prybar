use glam::Vec3;
use prybar_gltf::convention::Record;
use prybar_mdl::ModelIr;

use crate::read::Doc;
use crate::report::ImportReport;

/// What needs the whole model: its lighting origin and what is missing.
pub fn finish(ir: &mut ModelIr, doc: &Doc, record: Option<&Record>, report: &mut ImportReport) {
    if record.is_none_or(|r| r.illum_position.is_none()) {
        ir.illum_position = center(ir);
    }
    unread(doc, report);
}

/// Names what the file holds and the import does not read.
fn unread(doc: &Doc, report: &mut ImportReport) {
    let gltf = &doc.gltf;
    let prims = || gltf.meshes.iter().flat_map(|m| &m.primitives);
    let variants = "KHR_materials_variants";
    let kinds = [
        ("animations", !gltf.animations.is_empty()),
        ("shape keys", prims().any(|p| !p.targets.is_empty())),
        (
            "material variants (skins)",
            gltf.extensions_used.iter().any(|e| e == variants),
        ),
    ];
    for (what, _) in kinds.iter().filter(|k| k.1) {
        report.warn(format!("The {what} in the file are not imported"));
    }
}

/// Between the ends of the reference meshes, where studiomdl puts it when
/// a QC does not say.
fn center(ir: &ModelIr) -> [f32; 3] {
    let models = ir.body_parts.iter().flat_map(|p| &p.models);
    let at = models
        .flat_map(|m| &m.vertices)
        .map(|v| Vec3::from_array(v.position));
    let ends = at.fold(None, |ends: Option<(Vec3, Vec3)>, p| {
        let (low, high) = ends.unwrap_or((p, p));
        Some((low.min(p), high.max(p)))
    });
    ends.map_or([0.0; 3], |(low, high)| low.midpoint(high).to_array())
}
