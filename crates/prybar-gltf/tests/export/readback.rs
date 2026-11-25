//! Reads animation keys back out of an exported document.

use prybar_gltf::Document;
use prybar_mdl::ir::Pose;
use serde_json::Value;

/// `count * width` floats of accessor `i` (dense only).
fn floats(doc: &Document, i: u64) -> Vec<f32> {
    let acc = &doc.json["accessors"][i as usize];
    let view = &doc.json["bufferViews"][acc["bufferView"].as_u64().unwrap() as usize];
    let width = match acc["type"].as_str().unwrap() {
        "SCALAR" => 1,
        "VEC3" => 3,
        _ => 4,
    };
    let at = view["byteOffset"].as_u64().unwrap() as usize;
    let n = acc["count"].as_u64().unwrap() as usize * width;
    let bytes = &doc.bin[at..at + n * 4];
    let words = bytes.as_chunks::<4>().0;
    words.iter().map(|b| f32::from_le_bytes(*b)).collect()
}

/// The value channel `ch` of animation `a` holds at time `t`, or at
/// its first key when it has no key at `t` (a constant channel).
pub fn key_at(doc: &Document, a: &Value, ch: &Value, t: f32) -> Vec<f32> {
    let s = &a["samplers"][ch["sampler"].as_u64().unwrap() as usize];
    let at = |k: &str| s[k].as_u64().unwrap();
    let (times, values) = (floats(doc, at("input")), floats(doc, at("output")));
    let width = values.len() / times.len();
    let k = times
        .iter()
        .position(|&x| (x - t).abs() < 1e-6)
        .unwrap_or(0);
    values[k * width..(k + 1) * width].to_vec()
}

/// The pose value the channel should hold; quats compare up to sign.
pub fn expected(p: &Pose, path: &str, got: &[f32]) -> [f32; 4] {
    if path == "translation" {
        return [p.position[0], p.position[1], p.position[2], 0.0];
    }
    let q = p.quat;
    let dot: f32 = q.iter().zip(got).map(|(a, b)| a * b).sum();
    if dot < 0.0 {
        q.map(|c| -c)
    } else {
        q
    }
}
