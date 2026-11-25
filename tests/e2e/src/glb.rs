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

/// `(body group, choice, triangles, morph targets)` of every LOD 0
/// node, sorted; a blank choice (node without mesh) has `(0, 0)`.
pub fn choices(doc: &Value) -> Vec<crate::expect::Choice> {
    let nodes = doc["nodes"].as_array().map_or(&[][..], Vec::as_slice);
    let mut out: Vec<crate::expect::Choice> = nodes
        .iter()
        .filter(|n| n["extras"]["lod"] == 0)
        .filter_map(|n| {
            let x = &n["extras"];
            let (part, choice) = (x["bodygroup"].as_str()?, x["choice"].as_u64()?);
            let (tris, targets) = n["mesh"].as_u64().map_or((0, 0), |m| mesh(doc, m));
            Some((part.to_owned(), choice as usize, tris, targets))
        })
        .collect();
    out.sort();
    out
}

/// Triangles over all primitives of mesh `m`, and its morph targets.
fn mesh(doc: &Value, m: u64) -> (usize, usize) {
    let prims = doc["meshes"][m as usize]["primitives"]
        .as_array()
        .map_or(&[][..], Vec::as_slice);
    let count = |p: &Value| {
        let at = p["indices"].as_u64().unwrap_or(u64::MAX) as usize;
        doc["accessors"][at]["count"].as_u64().unwrap_or(0) as usize
    };
    let tris = prims.iter().map(|p| count(p) / 3).sum();
    let targets = prims
        .first()
        .and_then(|p| p["targets"].as_array())
        .map_or(0, Vec::len);
    (tris, targets)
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
