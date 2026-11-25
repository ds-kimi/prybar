//! Accessors that are not vertex attributes: animation keys and sparse
//! morph target deltas.

use serde_json::{json, Value};

use super::{min_max, Builder, FLOAT, UNSIGNED_INT};

impl Builder {
    /// Float data read by animation samplers: no bufferView target.
    pub fn keys(&mut self, data: &[f32], spec: (usize, &str), bounds: bool) -> usize {
        self.float_view(data, spec, bounds, None)
    }

    /// A `count`-element VEC3 accessor that is zero except at `at`
    /// (strictly increasing), where it holds `values` (3 floats each).
    /// Stored sparse, as a flex moves few of a mesh's vertices. Callers
    /// pass at least one index and finite values only.
    pub fn sparse(&mut self, count: usize, at: &[u32], values: &[f32], bounds: bool) -> usize {
        let idx: Vec<u8> = at.iter().flat_map(|i| i.to_le_bytes()).collect();
        let indices = self.view(&idx, None);
        let bytes: Vec<u8> = values.iter().flat_map(|f| f.to_le_bytes()).collect();
        let vals = self.view(&bytes, None);
        let mut extra = json!({ "sparse": {
            "count": at.len(),
            "indices": { "bufferView": indices, "componentType": UNSIGNED_INT },
            "values": { "bufferView": vals },
        }});
        if bounds {
            // Vertices left out of the sparse list are zero, and the
            // validator checks min/max against every element.
            let mut all = values.to_vec();
            if at.len() < count {
                all.extend([0.0; 3]);
            }
            let b = min_max(&all, 3);
            extra["min"] = b["min"].clone();
            extra["max"] = b["max"].clone();
        }
        let acc = json!({ "componentType": FLOAT, "count": count, "type": "VEC3" });
        self.push_accessor(acc, extra)
    }

    /// A `count`-element VEC3 accessor of zeros with no data at all, for
    /// a flex desc that does not move this mesh.
    pub fn zeros(&mut self, count: usize, bounds: bool) -> usize {
        let mut acc = json!({ "componentType": FLOAT, "count": count, "type": "VEC3" });
        if bounds {
            acc["min"] = json!([0.0, 0.0, 0.0]);
            acc["max"] = json!([0.0, 0.0, 0.0]);
        }
        self.push_accessor(acc, json!({}))
    }

    fn push_accessor(&mut self, mut acc: Value, extra: Value) -> usize {
        if let (Some(a), Value::Object(e)) = (acc.as_object_mut(), extra) {
            a.extend(e);
        }
        self.accessors.push(acc);
        self.accessors.len() - 1
    }
}
