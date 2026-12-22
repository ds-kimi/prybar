//! Attachments and the collision mesh.

use prybar_gltf::{export, Options};
use serde_json::Value;

use super::{fixtures::living, validate};

#[test]
fn attachments_and_collision_pass_the_validator() {
    let physics = Options {
        physics: true,
        ..Options::default()
    };
    let doc = export(&living(), &physics);
    validate::glb(&doc, "living");
    let nodes = doc.json["nodes"].as_array().unwrap();
    let named = |name: &str| nodes.iter().find(|n| n["name"] == name);
    assert_eq!(named("attachment:muzzle").unwrap()["extras"]["bone"], "arm");
    let hull = named("collision").unwrap();
    let prims = doc.json["meshes"][hull["mesh"].as_u64().unwrap() as usize]["primitives"].clone();
    let count =
        |acc: &Value| doc.json["accessors"][acc.as_u64().unwrap() as usize]["count"].clone();
    // Two boxes of eight corners: where they touch nothing is shared.
    assert_eq!(count(&prims[0]["attributes"]["POSITION"]), 16);
    assert!(prims[0]["material"].is_null());
}

/// The hulls would show in every viewer, so they are only there on
/// request.
#[test]
fn collision_is_left_out_by_default() {
    let doc = export(&living(), &Options::default());
    let nodes = doc.json["nodes"].as_array().unwrap();
    assert!(nodes.iter().all(|n| n["name"] != "collision"));
}
