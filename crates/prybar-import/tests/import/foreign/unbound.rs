//! Skins without inverse bind matrices.

use serde_json::json;

use crate::support::{read, File};

const FIRST: ([u8; 4], [f32; 4]) = ([0; 4], [1.0, 0.0, 0.0, 0.0]);

/// Without matrices the vertices are relative to the joint.
#[test]
fn skin_without_matrices_follows_its_joint() {
    let mut file = File::skinned(["root", "tip"], &[FIRST]);
    file.json["skins"] = json!([{ "joints": [2] }]);
    let ir = read(&file).unwrap().ir;
    let z = ir.body_parts[0].models[0].vertices[0].position[2];
    assert!((z - 39.37008).abs() < 1e-3, "{z}");
    assert_eq!(ir.bones[0].name, "tip");
}

/// The mesh stays on its bone when another skin set the bind pose, and a
/// skin without joints is still turned to Source's axes and size.
#[test]
fn skin_without_matrices_beside_a_posed_one() {
    let mut file = File::skinned(["root", "tip"], &[FIRST]);
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    nodes[2]["translation"] = json!([0.0, 3.0, 0.0]);
    nodes.push(json!({ "name": "glove", "mesh": 0, "skin": 1 }));
    nodes.push(json!({ "name": "loose", "mesh": 1, "skin": 2 }));
    let skins = file.json["skins"].as_array_mut().unwrap();
    skins.extend([json!({ "joints": [2] }), json!({ "joints": [] })]);
    let mut bare = file.json["meshes"][0].clone();
    let attributes = bare["primitives"][0]["attributes"].as_object_mut().unwrap();
    attributes.retain(|name, _| name == "POSITION");
    file.json["meshes"].as_array_mut().unwrap().push(bare);
    file.json["scenes"] = json!([{ "nodes": [0, 1, 3, 4] }]);
    let ir = read(&file).unwrap().ir;
    let part = |name: &str| ir.body_parts.iter().find(|p| p.name == name).unwrap();
    let at = |name: &str, i: usize| part(name).models[0].vertices[i].position;
    assert!(
        (at("glove", 0)[2] - 39.37008).abs() < 1e-3,
        "{:?}",
        at("glove", 0)
    );
    let far = (0..3).map(|i| at("loose", i)[2]).fold(0.0, f32::max);
    assert!((far - 78.74016).abs() < 1e-3, "{far}");
}
