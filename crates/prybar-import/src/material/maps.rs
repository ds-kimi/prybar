// limits: allow fns -- one short check per thing a VMT cannot say
use super::table::Table;
use super::Made;
use crate::mesh::placed;
use crate::read::{Doc, Material};
use crate::report::ImportReport;

/// Says what the materials ask for that a VMT made from them will not do.
pub fn unread(doc: &Doc, made: &[Made], report: &mut ImportReport) {
    let used = made.iter().filter_map(|m| m.source);
    let used: Vec<&Material> = used.map(|i| &doc.gltf.materials[i]).collect();
    let left = left_out(&used);
    if !left.is_empty() {
        report.warn(format!(
            "Source has no direct form for {} textures: they were left out",
            left.join(", ")
        ));
    }
    if any_mirrored(doc, &used) {
        report.warn("Source cannot mirror a repeated texture: it repeats plainly");
    }
    unlike(doc, &used, report);
    for m in used.iter().filter(|m| apart(m)) {
        report.warn(format!(
            "Material {:?} places its normal map with other UVs than its color: Source has one \
             set, the color's",
            m.name
        ));
    }
}

/// Warns when the materials one mesh wears in different skins place
/// their textures differently: its only UVs follow the first.
pub fn placed_apart(table: &Table<'_>, worn: &[usize], report: &mut ImportReport) {
    // Without a texture there is nothing to misplace.
    let textured = worn.iter().filter(|m| table.placing(**m).is_some());
    let first = placed(table.placing(worn[0]));
    let mut other = textured.filter(|m| placed(table.placing(**m)) != first);
    let other = other.next();
    if let Some(&other) = other {
        report.warn(format!(
            "Materials {} and {} are skins of one mesh and place their textures differently: \
             both follow the first",
            table.made[worn[0]].name, table.made[other].name
        ));
    }
}

/// Warns of materials that are more than a lit surface with a color.
fn unlike(doc: &Doc, used: &[&Material], report: &mut ImportReport) {
    let glows =
        |m: &&Material| m.emissive_texture.is_some() || m.emissive_factor.iter().any(|&c| c > 0.0);
    if used
        .iter()
        .any(|m| glows(m) || m.extensions.unlit.is_some())
    {
        report.warn("Glowing and unlit materials are written as lit ones: set $selfillum yourself");
    }
    let old = "KHR_materials_pbrSpecularGlossiness";
    if doc.gltf.extensions_used.iter().any(|e| e == old) {
        report.warn(format!("Textures in {old} are not read"));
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
        ("occlusion", any(|m| m.occlusion_texture.is_some())),
    ];
    kinds.iter().filter(|k| k.1).map(|k| k.0).collect()
}

/// Whether the normal map does not lie where the color texture does.
fn apart(m: &Material) -> bool {
    let base = m.pbr_metallic_roughness.base_color_texture.as_ref();
    let bump = m.normal_texture.as_ref();
    base.is_some() && bump.is_some() && placed(bump) != placed(base)
}

/// Whether a texture the import reads is mirrored each time it repeats.
fn any_mirrored(doc: &Doc, used: &[&Material]) -> bool {
    const MIRRORED: Option<u32> = Some(33648);
    let maps = |m: &&Material| {
        let base = m.pbr_metallic_roughness.base_color_texture.as_ref();
        [base, m.normal_texture.as_ref()].map(|t| t.map(|t| t.index))
    };
    let textures = used.iter().flat_map(maps).flatten();
    let textures = textures.filter_map(|t| doc.gltf.textures.get(t)?.sampler);
    let mut samplers = textures.filter_map(|s| doc.gltf.samplers.get(s));
    samplers.any(|s| s.wrap_s == MIRRORED || s.wrap_t == MIRRORED)
}
