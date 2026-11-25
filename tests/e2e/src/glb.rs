//! Reads the JSON chunk of a `.glb`; the counts checked live in its
//! accessors, so the binary chunk is not needed.

use serde_json::Value;

/// The JSON chunk, or `None` when `bytes` is no well-formed GLB.
pub fn json(bytes: &[u8]) -> Option<Value> {
    let word = |at: usize| -> Option<usize> {
        let b = bytes.get(at..at + 4)?;
        Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
    };
    if bytes.get(..4)? != b"glTF" {
        return None;
    }
    let size = word(12)?;
    serde_json::from_slice(bytes.get(20..20usize.checked_add(size)?)?).ok()
}

/// Triangles and morph targets of the LOD 0 node of body group `part`,
/// choice `choice`; `(0, 0)` for a blank choice, `None` when no such
/// node was written.
pub fn choice(doc: &Value, part: &str, choice: usize) -> Option<(usize, usize)> {
    let node = doc["nodes"].as_array()?.iter().find(|n| {
        let x = &n["extras"];
        x["bodygroup"] == part && x["choice"] == choice && x["lod"] == 0
    })?;
    let Some(mesh) = node["mesh"].as_u64() else {
        return Some((0, 0));
    };
    let prims = doc["meshes"][mesh as usize]["primitives"].as_array()?;
    let count = |p: &Value| {
        doc["accessors"][p["indices"].as_u64().unwrap_or(u64::MAX) as usize]["count"].as_u64()
    };
    let tris = prims
        .iter()
        .map(|p| count(p).unwrap_or(0) as usize / 3)
        .sum();
    let targets = prims
        .first()
        .and_then(|p| p["targets"].as_array())
        .map_or(0, Vec::len);
    Some((tris, targets))
}

/// `(name, frames)` of every animation, sorted.
pub fn animations(doc: &Value) -> Vec<(String, u64)> {
    let list = doc["animations"].as_array().map_or(&[][..], Vec::as_slice);
    let mut out: Vec<(String, u64)> = list
        .iter()
        .map(|a| {
            (
                a["name"].as_str().unwrap_or("").to_owned(),
                a["extras"]["frames"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    out.sort();
    out
}
