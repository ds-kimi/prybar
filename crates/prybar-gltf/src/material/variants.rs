use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::Part;
use serde_json::{json, Value};

use super::declare::root;
use super::Materials;
use crate::buffer::Builder;
use crate::convention::{MAX_VARIANTS, VARIANTS};

impl Materials<'_> {
    /// The primitive's `KHR_materials_variants` extension for skin `slot`:
    /// the material of each family, families sharing a material grouped.
    pub fn variants(&mut self, ir: &ModelIr, slot: usize, buf: &mut Builder) -> Option<Value> {
        root(ir)?;
        let mut groups: Vec<(usize, Vec<usize>)> = Vec::new();
        for (f, g) in self.families(ir, slot, buf).into_iter().enumerate() {
            match groups.iter_mut().find(|(k, _)| *k == g) {
                Some((_, fams)) => fams.push(f),
                None => groups.push((g, vec![f])),
            }
        }
        let mappings: Vec<Value> = groups
            .into_iter()
            .map(|(material, variants)| json!({ "material": material, "variants": variants }))
            .collect();
        Some(json!({ VARIANTS: { "mappings": mappings } }))
    }

    /// Whether any part's material, or any skin family's for its slot,
    /// has a normal map, so the vertices need TANGENT.
    pub fn normal_mapped(&mut self, ir: &ModelIr, parts: &[Part], buf: &mut Builder) -> bool {
        let mut gs = Vec::new();
        for p in parts {
            gs.push(self.get(ir, p.material, buf));
            gs.extend(self.families(ir, p.slot, buf));
        }
        gs.iter()
            .any(|&g| self.list[g]["normalTexture"].is_object())
    }

    /// The glTF material of `slot` in each skin family, worked out once
    /// per slot: every primitive and LOD of the slot shares it.
    fn families(&mut self, ir: &ModelIr, slot: usize, buf: &mut Builder) -> Vec<usize> {
        if let Some(gs) = self.slots.get(&slot) {
            return gs.clone();
        }
        let gs: Vec<usize> = ir
            .skins
            .iter()
            .take(MAX_VARIANTS)
            .map(|row| row.get(slot).map_or(slot, |&m| usize::from(m)))
            .collect::<Vec<_>>()
            .into_iter()
            .map(|m| self.get(ir, m, buf))
            .collect();
        self.slots.insert(slot, gs.clone());
        gs
    }
}
