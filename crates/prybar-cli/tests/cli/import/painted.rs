use crate::vtf_support;
use prybar_gltf::{MaterialInfo, Textures};
use prybar_mdl::ir::ModelIr;

/// Gives every material a small picture, so `import` has one to write.
pub struct Painted;

impl Textures for Painted {
    fn material(&mut self, ir: &ModelIr, index: usize) -> Result<MaterialInfo, String> {
        Ok(MaterialInfo {
            base: Some(format!("models/test/{}", ir.materials[index].name)),
            ..MaterialInfo::default()
        })
    }

    fn vtf(&mut self, _path: &str) -> Result<Vec<u8>, String> {
        let pixels = vtf_support::dxt1_red_blue();
        Ok(vtf_support::vtf(5, 13, (4, 4), 1, &pixels))
    }
}
