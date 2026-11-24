use prybar_mdl::ir::ModelIr;
use serde_json::{json, Value};

/// glTF materials created on first use, one per model material index.
#[derive(Debug, Default)]
pub struct Materials {
    index: Vec<(usize, usize)>,
    pub list: Vec<Value>,
}

impl Materials {
    /// The glTF material for model material `m`. A slot past the model's
    /// material table still gets a named material so nothing is lost.
    pub fn get(&mut self, ir: &ModelIr, m: usize) -> usize {
        if let Some(&(_, g)) = self.index.iter().find(|(k, _)| *k == m) {
            return g;
        }
        let name = ir
            .materials
            .get(m)
            .map_or_else(|| format!("missing material slot {m}"), |x| x.name.clone());
        self.list.push(json!({
            "name": name,
            "pbrMetallicRoughness": { "metallicFactor": 0.0, "roughnessFactor": 1.0 },
        }));
        self.index.push((m, self.list.len() - 1));
        self.list.len() - 1
    }
}
