//! Flexes as morph targets: one per flex desc, named, weights 0, and a
//! target holds the flex's deltas.

use prybar_gltf::{export, Options};

use super::{fixtures::flexed, validate};

#[test]
fn one_target_per_flex_desc_with_names() {
    let ir = flexed();
    let doc = export(&ir, &Options::default());
    validate::glb(&doc, "flexed");
    let mesh = &doc.json["meshes"][0];
    let targets = mesh["primitives"][0]["targets"].as_array().unwrap();
    assert_eq!(targets.len(), ir.flex_descs.len());
    assert_eq!(mesh["extras"]["targetNames"][1], "smile");
    assert_eq!(mesh["weights"].as_array().unwrap().len(), 3);
    let smile = &doc.json["accessors"][targets[1]["POSITION"].as_u64().unwrap() as usize];
    assert_eq!(smile["sparse"]["count"], 1);
    assert_eq!(smile["max"][0], 3.0);
    let blink = &doc.json["accessors"][targets[0]["POSITION"].as_u64().unwrap() as usize];
    assert!(blink["sparse"].is_null() && blink["bufferView"].is_null());
}

#[test]
fn meshes_without_flexes_get_no_targets() {
    let mut ir = flexed();
    ir.body_parts[0].models[0].meshes[0].flexes.clear();
    let doc = export(&ir, &Options::default());
    assert!(doc.json["meshes"][0]["primitives"][0]["targets"].is_null());
}
