use super::file::{at, Glb};
use serde_json::{json, Value};

impl Glb {
    /// Every number of accessor `index`, `width` per element.
    pub fn numbers(&self, index: &Value) -> Option<(Vec<f64>, usize)> {
        let acc = self.list("accessors").get(at(index)?)?;
        let (width, size) = layout(acc)?;
        let float = acc["componentType"] == 5126;
        let count = at(&acc["count"])?;
        // No view means zeros: a flex that leaves this mesh alone.
        let mut out = match acc["bufferView"].is_null() {
            true => vec![0.0; count * width],
            false => self.packed(acc, count, (width, size, float))?,
        };
        let sparse = &acc["sparse"];
        if let Some(n) = at(&sparse["count"]) {
            let (_, size_at) = layout(&json!({
                "type": "SCALAR", "componentType": sparse["indices"]["componentType"]
            }))?;
            let places = self.packed(&sparse["indices"], n, (1, size_at, false))?;
            let values = self.packed(&sparse["values"], n, (width, size, float))?;
            for (place, value) in places.iter().zip(values.chunks_exact(width)) {
                let from = *place as usize * width;
                out.get_mut(from..from + width)?.copy_from_slice(value);
            }
        }
        Some((out, width))
    }

    /// `count` elements from the view `from` names, of `width` numbers
    /// of `size` bytes each.
    fn packed(
        &self,
        from: &Value,
        count: usize,
        (width, size, float): (usize, usize, bool),
    ) -> Option<Vec<f64>> {
        let view = self.list("bufferViews").get(at(&from["bufferView"])?)?;
        let start = at(&view["byteOffset"]).unwrap_or(0) + at(&from["byteOffset"]).unwrap_or(0);
        let stride = at(&view["byteStride"]).unwrap_or(size * width);
        let mut out = Vec::new();
        for item in 0..count {
            let at = start + item * stride;
            let item = self.bin.get(at..at + size * width)?;
            out.extend(item.chunks_exact(size).map(|c| number(c, float)));
        }
        Some(out)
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
