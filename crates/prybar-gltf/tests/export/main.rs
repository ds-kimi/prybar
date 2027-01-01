//! End-to-end checks of the writer on synthetic models: the Khronos
//! validator (when installed), a JSON snapshot and arbitrary input.

mod animation;
mod arbitrary;
mod eyes;
mod hung;
mod materials;
mod morph;
mod readback;
mod texture_map;
mod validate;

use proptest::prelude::*;
use prybar_gltf::{export, Options, Units};
use prybar_testkit::models as fixtures;

/// Finite values plus the NaN and infinity a hostile file can hold.
fn float() -> impl Strategy<Value = f32> + Clone {
    prop_oneof![
        -50.0f32..50.0,
        Just(f32::NAN),
        Just(f32::INFINITY),
        Just(1e20),
        Just(0.0)
    ]
}

#[test]
fn rig_passes_the_validator_with_every_lod() {
    let ir = fixtures::rig();
    let doc = export(
        &ir,
        &Options {
            lods: true,
            ..Options::default()
        },
    );
    validate::glb(&doc, "rig");
    let names: Vec<&str> = doc.json["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|n| n["name"].as_str())
        .collect();
    assert!(names.contains(&"body/a"));
    assert!(names.contains(&"body/a/lod1"));
    assert!(names.contains(&"body/blank"));
    assert_eq!(doc.json["skins"][0]["joints"].as_array().unwrap().len(), 2);
}

#[test]
fn sample_model_passes_the_validator_and_matches_snapshot() {
    let ir = fixtures::sample();
    let doc = export(&ir, &Options::default());
    validate::glb(&doc, "sample");
    validate::gltf(&doc, "my sample#1");
    let mut json = doc.json.clone();
    json["asset"]["generator"] = "prybar".into();
    // Key order depends on whether another crate turns on serde_json's
    // preserve_order in the build, so the snapshot sorts it.
    insta::with_settings!({ sort_maps => true }, {
        insta::assert_json_snapshot!(json);
    });
}

#[test]
fn static_model_without_bones_converts_on_each_node() {
    let mut ir = fixtures::rig();
    ir.bones.clear();
    let doc = export(
        &ir,
        &Options {
            units: Units::Source,
            ..Options::default()
        },
    );
    validate::glb(&doc, "static");
    let node = &doc.json["nodes"][0];
    assert!(node["skin"].is_null() && node["scale"].is_null());
    assert!(node["rotation"].is_array());
    assert!(doc.json["skins"].is_null());
}
