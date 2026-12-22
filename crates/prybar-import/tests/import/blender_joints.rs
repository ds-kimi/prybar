use prybar_gltf::Units;
use serde_json::json;

use super::blender::through_blender;
use super::support::*;

/// Blender adds a joint for vertices without weights.
#[test]
fn helper_joint_is_dropped() {
    let mut file = through_blender(Units::Meters, true);
    add_joint(&mut file, "neutral_bone");
    let back = read(&file).unwrap();
    same(&rig(), &back.ir);
    // One the author made is a bone like any other.
    add_joint(&mut file, "tail");
    let back = read(&file).unwrap();
    let names: Vec<_> = back.ir.bones.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(names, ["root", "arm", "a_leg", "tail"]);
}

/// Nodes hold a posed frame; the inverse bind matrices still give the
/// bind pose, and a moved armature moves the model.
#[test]
fn posed_nodes_do_not_change_the_bind_pose() {
    let mut file = through_blender(Units::Meters, true);
    for node in file.json["nodes"].as_array_mut().unwrap() {
        if node["name"] == "arm" {
            node["rotation"] = json!([1.0, 0.0, 0.0, 0.0]);
        }
    }
    let back = read(&file).unwrap();
    same_bones(&rig(), &back.ir);
    assert!(back.report.warnings[0].contains("bind pose"));
    file.json["nodes"][0]["translation"] = json!([0.0, 0.254, 0.0]);
    let back = read(&file).unwrap();
    let z = back.ir.bones[0].position[2];
    assert!((z - 10.0).abs() < 1e-3, "{z}");
}
