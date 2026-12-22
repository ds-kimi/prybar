//! Files saved in the middle of an animation, or with more than one scene.

use serde_json::json;

use crate::support::{read, File};

const FIRST: ([u8; 4], [f32; 4]) = ([0; 4], [1.0, 0.0, 0.0, 0.0]);

/// Every joint posed: none alone may decide where the mesh goes.
#[test]
fn fully_posed_skeleton_keeps_its_bind_pose() {
    let mut file = File::skinned(["root", "tip"], &[FIRST]);
    let want = read(&file).unwrap().ir;
    file.json["nodes"][1]["rotation"] = json!([0.6, 0.0, 0.0, 0.8]);
    file.json["nodes"][2]["rotation"] = json!([0.0, 0.6, 0.0, 0.8]);
    let back = read(&file).unwrap();
    assert_eq!(back.ir.bones, want.bones);
    assert_eq!(back.ir.body_parts, want.body_parts);
    assert!(back.report.warnings[0].contains("2 bones"));
}

/// A mesh hanging from a posed joint goes back with it.
#[test]
fn rigid_mesh_follows_its_joint_to_the_bind_pose() {
    let mut file = File::skinned(["root", "tip"], &[FIRST]);
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    nodes.push(json!({ "name": "gun", "mesh": 0 }));
    nodes[2]["children"] = json!([3]);
    let at = |file: &File| {
        let ir = read(file).unwrap().ir;
        let gun = ir.body_parts.iter().find(|p| p.name == "gun").unwrap();
        gun.models[0].vertices[1].position
    };
    let want = at(&file);
    file.json["nodes"][2]["rotation"] = json!([0.0, 0.0, 0.6, 0.8]);
    let got = at(&file);
    assert!(
        want.iter().zip(got).all(|(a, b)| (a - b).abs() < 1e-3),
        "{want:?} vs {got:?}"
    );
}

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

/// Bones of a scene that is not shown are not the model's.
#[test]
fn other_scenes_are_left_out() {
    let mut file = File::skinned(["root", "tip"], &[FIRST]);
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    nodes.push(json!({ "name": "other" }));
    nodes.push(json!({ "name": "hidden", "mesh": 0, "skin": 1 }));
    let skins = file.json["skins"].as_array_mut().unwrap();
    skins.push(json!({ "joints": [3] }));
    file.json["scenes"] = json!([{ "nodes": [0, 1] }, { "nodes": [3, 4] }]);
    let back = read(&file).unwrap().ir;
    assert_eq!((back.bones.len(), back.body_parts.len()), (2, 1));
}
