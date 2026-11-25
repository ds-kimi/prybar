#[path = "../../../../prybar-vtf/tests/support/mod.rs"]
mod vtf_support;

use std::collections::HashMap;

use prybar_mdl::ir::ModelIr;
use prybar_render::{Alpha, MaterialInfo, Textures};

#[derive(Default)]
pub struct Map {
    pub mats: HashMap<usize, MaterialInfo>,
    pub files: HashMap<String, Vec<u8>>,
}

impl Textures for Map {
    fn material(&mut self, ir: &ModelIr, index: usize) -> Result<MaterialInfo, String> {
        let name = ir.materials.get(index).map_or("?", |m| m.name.as_str());
        self.mats
            .get(&index)
            .cloned()
            .ok_or(format!("Material {name} not found"))
    }

    fn vtf(&mut self, path: &str) -> Result<Vec<u8>, String> {
        self.files.get(path).cloned().ok_or("not found".into())
    }
}

/// A 4x4 uncompressed RGBA8888 texture of one color.
pub fn solid(rgba: [u8; 4]) -> Vec<u8> {
    vtf_support::vtf(5, 0, (4, 4), 1, &rgba.repeat(16))
}

/// Material `m` -> base texture `models/<name>` of color `rgba`.
pub fn with(map: &mut Map, m: usize, rgba: [u8; 4], alpha: Alpha) {
    let path = format!("models/t{m}");
    map.files.insert(path.clone(), solid(rgba));
    let info = MaterialInfo {
        base: Some(path),
        alpha,
        ..MaterialInfo::default()
    };
    map.mats.insert(m, info);
}
