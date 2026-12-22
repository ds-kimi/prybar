mod compare;
mod read;

use super::read::Glb;
use serde_json::json;

/// One skinned triangle, one joint at `x`, one two-key animation. The
/// buffer: indices, positions, inverse bind, times, translations.
fn glb(x: f32) -> Glb {
    let mut bin: Vec<u8> = [0u32, 1, 2].iter().flat_map(|i| i.to_le_bytes()).collect();
    let mut bind = [0.0f32; 16];
    (0..4).for_each(|i| bind[i * 5] = 1.0);
    bind[12] = -x;
    let floats = [&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0][..], &bind];
    let keys = [&[0.0, 1.0][..], &[x, 0.0, 0.0, x, 2.0, 0.0]];
    let all = floats.into_iter().chain(keys).flatten();
    bin.extend(all.flat_map(|f| f.to_le_bytes()));
    let view = |at: usize, len: usize| json!({ "byteOffset": at, "byteLength": len });
    let acc = |view: usize, count: usize, kind: &str| {
        let component = if view == 0 { 5125 } else { 5126 };
        json!({ "bufferView": view, "count": count, "type": kind, "componentType": component })
    };
    let json = json!({
        "scenes": [{ "nodes": [0, 1] }],
        "nodes": [
            { "name": "hip", "translation": [x, 0.0, 0.0] },
            { "name": "body/a", "mesh": 0, "skin": 0 },
        ],
        "skins": [{ "joints": [0], "inverseBindMatrices": 2 }],
        "meshes": [{ "primitives": [{ "indices": 0, "attributes": { "POSITION": 1, "NORMAL": 1, "TEXCOORD_0": 5 } }] }],
        "animations": [{ "name": "walk", "samplers": [{ "input": 3, "output": 4 }],
            "channels": [{ "sampler": 0, "target": { "node": 0, "path": "translation" } }] }],
        "bufferViews": [view(0, 12), view(12, 36), view(48, 64), view(112, 8), view(120, 24), view(12, 24)],
        "accessors": [acc(0, 3, "SCALAR"), acc(1, 3, "VEC3"), acc(2, 1, "MAT4"),
            acc(3, 2, "SCALAR"), acc(4, 2, "VEC3"), acc(5, 3, "VEC2")],
    });
    Glb { json, bin }
}
