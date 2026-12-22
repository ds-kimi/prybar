use super::file::{at, Glb};
use serde_json::Value;

impl Glb {
    /// Every number of accessor `index`, `width` per element.
    pub fn numbers(&self, index: &Value) -> Option<(Vec<f64>, usize)> {
        let acc = self.list("accessors").get(at(index)?)?;
        let (width, size) = layout(acc)?;
        let view = self.list("bufferViews").get(at(&acc["bufferView"])?)?;
        let float = acc["componentType"] == 5126;
        let start = at(&view["byteOffset"]).unwrap_or(0) + at(&acc["byteOffset"]).unwrap_or(0);
        let stride = at(&view["byteStride"]).unwrap_or(size * width);
        let mut out = Vec::new();
        for item in 0..at(&acc["count"])? {
            let from = start + item * stride;
            let item = self.bin.get(from..from + size * width)?;
            out.extend(item.chunks_exact(size).map(|c| number(c, float)));
        }
        Some((out, width))
    }
}

/// Numbers per element and bytes per number, for the types meshes, skins
/// and animations use here.
fn layout(acc: &Value) -> Option<(usize, usize)> {
    let width = match acc["type"].as_str()? {
        "SCALAR" => 1,
        "VEC2" => 2,
        "VEC3" => 3,
        "VEC4" => 4,
        "MAT4" => 16,
        _ => return None,
    };
    let size = match acc["componentType"].as_u64()? {
        5121 => 1,
        5123 => 2,
        5125 | 5126 => 4,
        _ => return None,
    };
    Some((width, size))
}

fn number(bytes: &[u8], float: bool) -> f64 {
    let mut four = [0; 4];
    four[..bytes.len()].copy_from_slice(bytes);
    if float {
        f64::from(f32::from_le_bytes(four))
    } else {
        f64::from(u32::from_le_bytes(four))
    }
}
