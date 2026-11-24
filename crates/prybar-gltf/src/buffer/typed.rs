use serde_json::{json, Value};

use super::{Builder, ARRAY_BUFFER, ELEMENT_ARRAY_BUFFER, FLOAT, UNSIGNED_BYTE, UNSIGNED_INT};

impl Builder {
    /// Float accessor of `width` components (`kind` is VEC2, VEC3, VEC4
    /// or MAT4). `bounds` adds min/max, which POSITION requires. Callers
    /// pass finite values only.
    pub fn floats(&mut self, data: &[f32], (width, kind): (usize, &str), bounds: bool) -> usize {
        let bytes: Vec<u8> = data.iter().flat_map(|f| f.to_le_bytes()).collect();
        let target = (kind != "MAT4").then_some(ARRAY_BUFFER);
        let view = self.view(&bytes, target);
        let extra = if bounds {
            min_max(data, width)
        } else {
            json!({})
        };
        let count = data.len() / width.max(1);
        self.accessor(view, (FLOAT, count, kind), extra)
    }

    pub fn indices(&mut self, data: &[u32]) -> usize {
        let bytes: Vec<u8> = data.iter().flat_map(|i| i.to_le_bytes()).collect();
        let view = self.view(&bytes, Some(ELEMENT_ARRAY_BUFFER));
        self.accessor(view, (UNSIGNED_INT, data.len(), "SCALAR"), json!({}))
    }

    /// JOINTS_0 as four unsigned bytes per vertex: a Source vertex names
    /// bones by a byte index, so a byte always fits.
    pub fn joints(&mut self, data: &[[u8; 4]]) -> usize {
        let view = self.view(data.as_flattened(), Some(ARRAY_BUFFER));
        self.accessor(view, (UNSIGNED_BYTE, data.len(), "VEC4"), json!({}))
    }
}

/// Written as the exact f64 of each f32 so the validator's comparison
/// with the buffer contents matches to the bit.
fn min_max(data: &[f32], width: usize) -> Value {
    let mut min = vec![f32::MAX; width];
    let mut max = vec![f32::MIN; width];
    for v in data.chunks_exact(width.max(1)) {
        for (c, &x) in v.iter().enumerate() {
            min[c] = min[c].min(x);
            max[c] = max[c].max(x);
        }
    }
    let wide = |v: Vec<f32>| v.into_iter().map(f64::from).collect::<Vec<_>>();
    json!({ "min": wide(min), "max": wide(max) })
}
