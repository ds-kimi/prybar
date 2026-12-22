use prybar_gltf::convention::Record;

use super::Made;
use crate::mesh::placed;
use crate::read::{Doc, Material};
use crate::report::ImportReport;

/// Says what the materials ask for that a VMT made from them will not do.
pub fn unread(doc: &Doc, made: &[Made], record: Option<&Record>, report: &mut ImportReport) {
    let used = made.iter().filter_map(|m| m.source);
    let used: Vec<&Material> = used.map(|i| &doc.gltf.materials[i]).collect();
    let left = left_out(&used);
    if !left.is_empty() {
        report.warn(format!(
            "Source has no direct form for {} textures: they were left out",
            left.join(", ")
        ));
    }
    let old = "KHR_materials_pbrSpecularGlossiness";
    if record.is_none() && doc.gltf.extensions_used.iter().any(|e| e == old) {
        report.warn(format!("Textures in {old} are not read"));
    }
    for m in used.iter().filter(|m| apart(m)) {
        report.warn(format!(
            "Material {:?} places its normal map with other UVs than its color: Source has one \
             set, the color's",
            m.name
        ));
    }
}

/// The kinds of texture `used` has that no VMT key takes as they are.
fn left_out(used: &[&Material]) -> Vec<&'static str> {
    let any = |f: fn(&Material) -> bool| used.iter().any(|m| f(m));
    let rough = |m: &Material| {
        m.pbr_metallic_roughness
            .metallic_roughness_texture
            .is_some()
    };
    let kinds = [
        ("roughness and metal", any(rough)),
        ("glow", any(|m| m.emissive_texture.is_some())),
        ("occlusion", any(|m| m.occlusion_texture.is_some())),
    ];
    kinds.iter().filter(|k| k.1).map(|k| k.0).collect()
}

/// Whether the normal map does not lie where the color texture does.
fn apart(m: &Material) -> bool {
    let base = m.pbr_metallic_roughness.base_color_texture.as_ref();
    let at = |t| Some(placed(t));
    m.normal_texture
        .as_ref()
        .is_some_and(|n| at(n) != base.map_or(Some((0, glam::DAffine2::IDENTITY)), at))
}
