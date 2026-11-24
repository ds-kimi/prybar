use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::Part;
use serde_json::{json, Map, Value};

use super::Materials;
use crate::buffer::Builder;

/// Families past this are left out of the variants: real models have a
/// few dozen at most, a hostile header could claim thousands and multiply
/// the mappings of every primitive.
pub const MAX_VARIANTS: usize = 256;

/// One variant per skin family, named `skinN`, when there is more than one.
pub fn root(ir: &ModelIr) -> Option<Value> {
    if ir.skins.len() < 2 {
        return None;
    }
    let variants: Vec<Value> = (0..ir.skins.len().min(MAX_VARIANTS))
        .map(|f| json!({ "name": format!("skin{f}") }))
        .collect();
    Some(json!({ "variants": variants }))
}

impl Materials<'_> {
    /// The primitive's `KHR_materials_variants` extension for skin `slot`:
    /// the material of each family, families sharing a material grouped.
    pub fn variants(&mut self, ir: &ModelIr, slot: usize, buf: &mut Builder) -> Option<Value> {
        root(ir)?;
        let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
        for (f, row) in ir.skins.iter().take(MAX_VARIANTS).enumerate() {
            let m = row.get(slot).map_or(slot, |&m| usize::from(m));
            let g = self.get(ir, m, buf);
            match groups.iter_mut().find(|(k, _)| *k == g) {
                Some((_, fams)) => fams.push(f),
                None => groups.push((g, vec![f])),
            }
        }
        let mappings: Vec<Value> = groups
            .into_iter()
            .map(|(material, variants)| json!({ "material": material, "variants": variants }))
            .collect();
        Some(json!({ "KHR_materials_variants": { "mappings": mappings } }))
    }

    /// Whether any part's material, or any skin family's for its slot,
    /// has a normal map, so the vertices need TANGENT.
    pub fn normal_mapped(&mut self, ir: &ModelIr, parts: &[Part], buf: &mut Builder) -> bool {
        let mut gs = Vec::new();
        for p in parts {
            gs.push(self.get(ir, p.material, buf));
            for row in ir.skins.iter().take(MAX_VARIANTS) {
                let m = row.get(p.slot).map_or(p.slot, |&m| usize::from(m));
                gs.push(self.get(ir, m, buf));
            }
        }
        gs.iter()
            .any(|&g| self.list[g]["normalTexture"].is_object())
    }
}

/// Declares `KHR_materials_variants` on the document when the model has
/// more than one skin family. It is optional: viewers without it show
/// the first family, which is the primitives' default material.
pub fn extend(doc: &mut Value, ir: &ModelIr, notes: &mut Vec<String>) {
    let (Some(ext), Value::Object(doc)) = (root(ir), doc) else {
        return;
    };
    if ir.skins.len() > MAX_VARIANTS {
        notes.push(format!(
            "Only the first {MAX_VARIANTS} of {} skin families became material variants",
            ir.skins.len()
        ));
    }
    let mut exts = Map::new();
    exts.insert("KHR_materials_variants".into(), ext);
    doc.insert("extensions".into(), Value::Object(exts));
    doc.insert("extensionsUsed".into(), json!(["KHR_materials_variants"]));
}
