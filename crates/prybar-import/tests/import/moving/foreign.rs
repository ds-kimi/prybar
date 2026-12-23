//! What Blender users make that no export has.

use prybar_testkit::models::{flexed, living};
use serde_json::json;

use super::{hung::hulls, whole};
use crate::support::read;

/// An empty put under another bone follows that one, whatever its
/// property still says.
#[test]
fn an_attachment_is_moved_to_a_bone() {
    let mut file = whole(&living());
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    let of = |nodes: &[serde_json::Value], name: &str| {
        nodes.iter().position(|n| n["name"] == name).unwrap()
    };
    let (eyes, arm) = (of(nodes, "attachment:eyes"), of(nodes, "arm"));
    for node in nodes.iter_mut() {
        if let Some(all) = node.get_mut("children").and_then(|c| c.as_array_mut()) {
            all.retain(|c| *c != json!(eyes));
        }
    }
    nodes[arm]["children"] = json!([eyes]);
    let back = read(&file).unwrap().ir;
    let eyes = back.attachments.iter().find(|a| a.name == "eyes");
    assert_eq!(eyes.unwrap().bone, 1);
}

/// Names Source has no letters for stay apart, and are told.
#[test]
fn shape_names_in_other_alphabets() {
    let mut ir = flexed();
    ir.body_parts[0].base = 1;
    ir.body_parts[0].models.truncate(1);
    let mut second = ir.body_parts[0].models[0].meshes[0].flexes[0].clone();
    second.desc = 2;
    ir.body_parts[0].models[0].meshes[0].flexes.push(second);
    (ir.flex_descs[1], ir.flex_descs[2]) = ("あ".into(), "い".into());
    let back = read(&whole(&ir)).unwrap();
    let mut names = back.ir.flex_descs.clone();
    names.dedup();
    assert_eq!(names, back.ir.flex_descs);
    assert!(names.len() >= 2, "{names:?}");
    assert!(back.report.warnings.iter().any(|w| w.contains("い -> _")));
}

/// Hulls that share a corner with one normal are still two, and those of
/// two bones are told to need the ragdoll.
#[test]
fn hulls_stay_apart() {
    let mut ir = living();
    let mut file = whole(&ir);
    let meshes = file.json["meshes"].as_array().unwrap().len();
    let at = &file.json["meshes"][meshes - 1]["primitives"][0]["attributes"]["POSITION"];
    let count = file.json["accessors"][at.as_u64().unwrap() as usize]["count"].as_u64();
    let up = [0.0, 0.0, 1.0].repeat(count.unwrap() as usize);
    let up = file.floats(&up, "VEC3");
    file.json["meshes"][meshes - 1]["primitives"][0]["attributes"]["NORMAL"] = up.into();
    assert_eq!(hulls(&read(&file).unwrap().ir).len(), 2);
    let solids = &mut ir.physics.as_mut().unwrap().solids;
    let mut other = solids[0].clone();
    other.pieces.iter_mut().for_each(|p| p.bone = 1);
    solids.push(other);
    let blocks = &mut ir.physics.as_mut().unwrap().blocks;
    let mut second = blocks[0].clone();
    second.pairs = vec![("index".into(), "1".into()), ("name".into(), "arm".into())];
    blocks.insert(1, second);
    let back = read(&whole(&ir)).unwrap();
    let told = |w: &String| w.contains("follows several bones");
    assert!(back.report.warnings.iter().any(told), "{:?}", back.report);
}
