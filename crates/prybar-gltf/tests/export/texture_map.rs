//! An in-memory texture source for the material tests, and a reader
//! for the PNG files the export embeds.

#[path = "../../../prybar-vtf/tests/support/mod.rs"]
mod vtf_support;

use std::collections::HashMap;

use prybar_gltf::{Alpha, Document, MaterialInfo, Textures};
use prybar_mdl::ir::ModelIr;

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

/// Material 0 has a red/blue base and a normal map; material 1 is only
/// given when `second` is set, with a texture nobody holds.
pub fn source(second: Option<Alpha>) -> Map {
    let vtf = vtf_support::vtf(5, 13, (4, 4), 1, &vtf_support::dxt1_red_blue());
    let mut map = Map::default();
    map.files.insert("models/wood".into(), vtf.clone());
    map.files.insert("models/wood_normal".into(), vtf);
    let info = |base: &str, bump: Option<&str>, alpha| MaterialInfo {
        base: Some(base.into()),
        bump: bump.map(Into::into),
        alpha,
        double_sided: false,
        notes: Vec::new(),
    };
    map.mats.insert(
        0,
        info("models/wood", Some("models/wood_normal"), Alpha::Opaque),
    );
    if let Some(alpha) = second {
        map.mats.insert(1, info("models/gone", None, alpha));
    }
    map
}

/// Decoded RGBA of image `i`, read back from the buffer.
pub fn image(doc: &Document, i: usize) -> Vec<u8> {
    let view =
        &doc.json["bufferViews"][doc.json["images"][i]["bufferView"].as_u64().unwrap() as usize];
    let at = view["byteOffset"].as_u64().unwrap() as usize;
    let len = view["byteLength"].as_u64().unwrap() as usize;
    let dec = png::Decoder::new(std::io::Cursor::new(&doc.bin[at..at + len]));
    let mut reader = dec.read_info().unwrap();
    let mut out = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut out).unwrap();
    out
}
