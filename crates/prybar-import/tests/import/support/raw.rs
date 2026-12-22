use std::collections::BTreeSet;
use std::ops::Range;

use serde_json::Value;

use super::File;

/// Where accessor `acc` lies (one tightly packed view each, as our
/// writer lays them out).
pub fn bytes_at(file: &File, acc: usize) -> Range<usize> {
    let view = file.json["accessors"][acc]["bufferView"].as_u64().unwrap();
    let view = &file.json["bufferViews"][view as usize];
    let at = view["byteOffset"].as_u64().unwrap() as usize;
    at..at + view["byteLength"].as_u64().unwrap() as usize
}

pub fn bytes(file: &File, acc: usize) -> (Vec<u8>, Value) {
    let data = file.bin[bytes_at(file, acc)].to_vec();
    (data, file.json["accessors"][acc].clone())
}

/// The accessors any primitive uses for `name`, each once.
pub fn attributes(file: &File, name: &str) -> BTreeSet<usize> {
    let meshes = file.json["meshes"].as_array().into_iter().flatten();
    let prims = meshes.flat_map(|m| m["primitives"].as_array().into_iter().flatten());
    let found = prims.filter_map(|p| p["attributes"][name].as_u64());
    found.map(|i| i as usize).collect()
}
