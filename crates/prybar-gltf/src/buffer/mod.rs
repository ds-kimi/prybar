//! The binary buffer and the bufferViews and accessors that slice it.

mod typed;

use serde_json::{json, Value};

pub const ARRAY_BUFFER: u32 = 34962;
pub const ELEMENT_ARRAY_BUFFER: u32 = 34963;
pub const FLOAT: u32 = 5126;
pub const UNSIGNED_BYTE: u32 = 5121;
pub const UNSIGNED_INT: u32 = 5125;
/// Real Source models stay far below this; a hostile one claiming many
/// huge body groups would otherwise exhaust memory before the 4 GiB GLB
/// limit is even checked.
pub const MAX_BIN: usize = 1 << 30;
/// Embedded images may use half of [`MAX_BIN`], so many skins of large
/// textures cannot crowd the geometry out of the export.
pub const MAX_IMAGES: usize = MAX_BIN / 2;

#[derive(Debug, Default)]
pub struct Builder {
    pub bin: Vec<u8>,
    pub views: Vec<Value>,
    pub accessors: Vec<Value>,
}

impl Builder {
    /// Appends `bytes` as a new bufferView. Starts are kept 4-byte aligned
    /// because every accessor component type needs at most that.
    pub fn view(&mut self, bytes: &[u8], target: Option<u32>) -> usize {
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        let mut view = json!({
            "buffer": 0,
            "byteOffset": self.bin.len(),
            "byteLength": bytes.len(),
        });
        if let Some(t) = target {
            view["target"] = t.into();
        }
        self.bin.extend_from_slice(bytes);
        self.views.push(view);
        self.views.len() - 1
    }

    pub fn full(&self) -> bool {
        self.bin.len() >= MAX_BIN
    }

    /// Adds an accessor over a whole view; `extra` holds min/max or
    /// `normalized` when the kind needs them.
    pub fn accessor(&mut self, view: usize, spec: (u32, usize, &str), extra: Value) -> usize {
        let (component, count, kind) = spec;
        let mut acc = json!({
            "bufferView": view,
            "componentType": component,
            "count": count,
            "type": kind,
        });
        if let (Some(a), Value::Object(e)) = (acc.as_object_mut(), extra) {
            a.extend(e);
        }
        self.accessors.push(acc);
        self.accessors.len() - 1
    }
}
