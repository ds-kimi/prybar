use serde_json::{json, Value};

use crate::buffer::Builder;
use crate::convention::RecordedPart;
use crate::material::{Materials, Textures};
use crate::morph::Morph;

/// What morph targets may still use: references in the JSON (target
/// copies in primitives, weights, names) and buffer bytes. The bytes are
/// a quarter of the buffer, so flexes of early body groups cannot push
/// later geometry out.
#[derive(Debug)]
pub struct Room {
    pub refs: usize,
    pub bytes: usize,
}

/// Everything gathered while walking the model.
pub struct State<'a> {
    pub buf: Builder,
    pub nodes: Vec<Value>,
    pub meshes: Vec<Value>,
    pub mats: Materials<'a>,
    pub notes: Vec<String>,
    /// Vertex accessors of the choice being written, shared by its LODs.
    pub attrs: Option<Value>,
    /// Morph targets of the choice being written, shared by its LODs.
    pub morph: Option<Morph>,
    pub anims: Vec<Value>,
    /// Which sequences `anims` holds.
    pub sequences: Vec<usize>,
    /// Body part and choice names of the nodes.
    pub labels: Vec<RecordedPart>,
    pub room: Room,
    /// Set once the size cap was hit, so it is noted only once.
    pub skipped: bool,
}

impl<'a> State<'a> {
    pub fn new(textures: &'a mut dyn Textures) -> Self {
        State {
            buf: Builder::default(),
            nodes: Vec::new(),
            meshes: Vec::new(),
            mats: Materials::new(textures),
            notes: Vec::new(),
            attrs: None,
            morph: None,
            anims: Vec::new(),
            sequences: Vec::new(),
            labels: Vec::new(),
            room: Room {
                refs: crate::buffer::MAX_ACCESSORS,
                bytes: crate::buffer::MAX_BIN / 4,
            },
            skipped: false,
        }
    }

    /// The top-level arrays, taken out in glTF order. The buffer is only
    /// declared when it holds bytes.
    pub fn lists(&mut self, skins: Vec<Value>) -> [(&'static str, Vec<Value>); 11] {
        let len = self.buf.bin.len();
        let buffers = (len > 0).then(|| json!({ "byteLength": len }));
        [
            ("nodes", std::mem::take(&mut self.nodes)),
            ("meshes", std::mem::take(&mut self.meshes)),
            ("materials", std::mem::take(&mut self.mats.list)),
            ("skins", skins),
            ("animations", std::mem::take(&mut self.anims)),
            ("textures", std::mem::take(&mut self.mats.textures)),
            ("images", std::mem::take(&mut self.mats.images)),
            ("samplers", std::mem::take(&mut self.mats.samplers)),
            ("accessors", std::mem::take(&mut self.buf.accessors)),
            ("bufferViews", std::mem::take(&mut self.buf.views)),
            ("buffers", buffers.into_iter().collect()),
        ]
    }

    /// Every note once, export notes (size cap, variants) before material
    /// ones: one cause (no lookup, a shared missing texture) should not
    /// repeat per material.
    pub fn notes(&mut self) -> Vec<String> {
        let mut all = std::mem::take(&mut self.notes);
        all.append(&mut self.mats.notes);
        let mut seen = std::collections::HashSet::new();
        all.retain(|n| seen.insert(n.clone()));
        all
    }
}
