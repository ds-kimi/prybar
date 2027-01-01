//! glTF materials from the model's VMTs: base color, normal map, alpha
//! mode, and skin families as `KHR_materials_variants`. A material or
//! texture that cannot be found is drawn with Source's pink and black
//! checker and noted, so the gap is visible in any viewer.

mod declare;
mod eye;
mod maps;
mod png;
mod texture;
mod variants;

use std::collections::{BTreeMap, HashMap};

use prybar_mdl::ir::ModelIr;
use serde_json::{json, Value};

pub use declare::extend;
pub use png::checker as checker_png;
pub use prybar_scene::material::{Alpha, Iris, MaterialInfo, NoTextures, Textures};

use crate::buffer::Builder;
use crate::convention::MaterialPaths;

/// glTF materials, images and textures, created on first use.
pub struct Materials<'a> {
    src: &'a mut dyn Textures,
    /// Model material index -> glTF material.
    index: HashMap<usize, usize>,
    /// Skin slot -> glTF material of each family (see `families`).
    slots: HashMap<usize, Vec<usize>>,
    pub list: Vec<Value>,
    pub images: Vec<Value>,
    pub textures: Vec<Value>,
    pub samplers: Vec<Value>,
    /// `(path, is normal map)` -> glTF texture, `None` once it failed.
    cache: HashMap<(String, bool), Option<usize>>,
    checker: Option<usize>,
    /// Bytes of embedded images so far, kept under `MAX_IMAGES`.
    image_bytes: usize,
    /// Samplers by the VTF flags they stand for.
    sampler: HashMap<u32, usize>,
    pub notes: Vec<String>,
    /// Texture paths of each material looked up, by name.
    pub paths: BTreeMap<String, MaterialPaths>,
}

impl<'a> Materials<'a> {
    pub fn new(src: &'a mut dyn Textures) -> Self {
        Materials {
            src,
            index: HashMap::new(),
            slots: HashMap::new(),
            list: Vec::new(),
            images: Vec::new(),
            textures: Vec::new(),
            samplers: Vec::new(),
            cache: HashMap::new(),
            checker: None,
            image_bytes: 0,
            sampler: HashMap::new(),
            notes: Vec::new(),
            paths: BTreeMap::new(),
        }
    }

    /// The glTF material for model material `m`. A slot past the model's
    /// material table still gets a named (checker) material.
    pub fn get(&mut self, ir: &ModelIr, m: usize, buf: &mut Builder) -> usize {
        if let Some(&g) = self.index.get(&m) {
            return g;
        }
        let mat = self.build(ir, m, buf);
        self.list.push(mat);
        self.index.insert(m, self.list.len() - 1);
        self.list.len() - 1
    }

    fn build(&mut self, ir: &ModelIr, m: usize, buf: &mut Builder) -> Value {
        let name = ir
            .materials
            .get(m)
            .map_or_else(|| format!("missing material slot {m}"), |x| x.name.clone());
        let (mut info, found) = match self.src.material(ir, m) {
            Ok(info) => (info, true),
            Err(why) => {
                self.notes.push(format!("{why}; drawn as a checker"));
                (MaterialInfo::default(), false)
            }
        };
        self.notes.append(&mut info.lookup);
        self.notes.append(&mut info.notes);
        if found && info.base.is_none() {
            let why = "has no base texture; drawn as a checker";
            self.notes.push(format!("Material {name} {why}"));
        }
        let (base, normal) = self.maps((ir, m, &name), &info, buf);
        finish(name, base, normal, &info)
    }
}

/// The material JSON. Source surfaces are not metallic and their gloss
/// lives in shader parameters glTF lacks, so they are fully rough.
fn finish(name: String, base: usize, normal: Option<usize>, info: &MaterialInfo) -> Value {
    let mut mat = json!({
        "name": name,
        "pbrMetallicRoughness": {
            "baseColorTexture": { "index": base },
            "metallicFactor": 0.0,
            "roughnessFactor": 1.0,
        },
    });
    if let Some(n) = normal {
        mat["normalTexture"] = json!({ "index": n });
    }
    match info.alpha {
        Alpha::Opaque => {}
        Alpha::Mask(c) => {
            mat["alphaMode"] = json!("MASK");
            mat["alphaCutoff"] = json!(if c.is_finite() {
                c.clamp(0.0, 1.0)
            } else {
                0.5
            });
        }
        Alpha::Blend => mat["alphaMode"] = json!("BLEND"),
    }
    if info.double_sided {
        mat["doubleSided"] = true.into();
    }
    mat
}
