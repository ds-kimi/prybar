// limits: allow fns -- two helpers only these edits use
//! What people do to an export in Blender before sending it back.

use prybar_gltf::Units;
use prybar_mdl::ir::ModelIr;
use serde_json::{json, Value};

use crate::blender::through_blender;
use crate::support::*;

/// The node of that name, duplicated under another one.
fn copy(file: &mut File, from: &str, to: &str) {
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    let mut node = nodes.iter().find(|n| n["name"] == from).unwrap().clone();
    node["name"] = to.into();
    nodes.push(node);
    let new = Value::from(nodes.len() - 1);
    nodes[0]["children"].as_array_mut().unwrap().push(new);
}

fn choices(ir: &ModelIr, part: &str) -> Vec<String> {
    let part = ir.body_parts.iter().find(|p| p.name == part).unwrap();
    part.models.iter().map(|m| m.name.clone()).collect()
}

/// New objects never renumber or join what the model already had.
#[test]
fn copies_and_new_objects_stay_apart() {
    let mut file = through_blender(Units::Meters, true);
    copy(&mut file, "body/a", "body/a.001");
    copy(&mut file, "body/a", "Body");
    let back = read(&file).unwrap().ir;
    assert_eq!(choices(&back, "body"), ["a", "blank", "a.001"]);
    let parts: Vec<_> = back.body_parts.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(parts, ["body", "hat", "Body_2"]);
    // The original deleted, two numbered copies left: two choices.
    let mut file = through_blender(Units::Meters, false);
    copy(&mut file, "body/a", "body/a.002");
    for node in file.json["nodes"].as_array_mut().unwrap() {
        if node["name"] == "body/a" {
            node["name"] = json!("body/a.001");
        }
    }
    let mut names = choices(&read(&file).unwrap().ir, "body");
    names.sort();
    assert_eq!(names, ["a", "a.001", "a.002", "blank"]);
}

/// `$lod` counts levels for the whole model.
#[test]
fn lods_stay_aligned_and_ascending() {
    let mut file = through_blender(Units::Meters, true);
    copy(&mut file, "body/a/lod1", "body/a/lod3");
    let back = read(&file).unwrap().ir;
    let lods = &back.body_parts[0].models[0].lods;
    let distances: Vec<f32> = lods.iter().map(|l| l.switch_point).collect();
    assert_eq!(distances, [0.0, 15.0, 25.0, 35.0]);
    let count = |n: usize| -> usize { lods[n].meshes.iter().map(|m| m.triangles.len()).sum() };
    assert_eq!([count(0), count(1), count(2), count(3)], [2, 1, 1, 1]);
}

/// A choice with fewer LODs than another keeps its last one: studiomdl
/// would go back to full detail.
#[test]
fn a_choice_never_goes_back_to_lod_0() {
    let mut file = through_blender(Units::Meters, true);
    copy(&mut file, "body/a", "hat/b");
    copy(&mut file, "body/a/lod1", "hat/b/lod1");
    copy(&mut file, "body/a/lod1", "hat/b/lod2");
    let back = read(&file).unwrap().ir;
    let lods = &back.body_parts[0].models[0].lods;
    let count = |n: usize| -> usize { lods[n].meshes.iter().map(|m| m.triangles.len()).sum() };
    assert_eq!((lods.len(), count(1), count(2)), (3, 1, 1));
}

/// A shadow LOD stays last when a level is added after it.
#[test]
fn shadow_lod_stays_last() {
    let mut ir = rig();
    ir.body_parts[0].models[0].lods[1].switch_point = -1.0;
    let mut file: File = crate::roundtrip::exported(&ir, Units::Meters);
    under_armature(&mut file);
    copy(&mut file, "body/a", "body/a/lod2");
    let back = read(&file).unwrap().ir;
    let lods = &back.body_parts[0].models[0].lods;
    let shape = |l: &prybar_mdl::ir::Lod| {
        let count: usize = l.meshes.iter().map(|m| m.triangles.len()).sum();
        (l.switch_point, count)
    };
    let lods: Vec<_> = lods.iter().map(shape).collect();
    assert_eq!(lods, [(0.0, 2), (10.0, 2), (-1.0, 1)]);
}

/// LODs added to a file that held LOD 0 only are all ordinary.
#[test]
fn added_lods_are_not_the_shadow() {
    let mut ir = rig();
    ir.body_parts[0].models[0].lods[1].switch_point = -1.0;
    let mut file: File = prybar_gltf::export(&ir, &Default::default()).into();
    under_armature(&mut file);
    (1..4).for_each(|n| copy(&mut file, "body/a", &format!("body/a/lod{n}")));
    let back = read(&file).unwrap().ir;
    let lods = back.body_parts[0].models[0].lods.iter();
    let distances: Vec<f32> = lods.map(|l| l.switch_point).collect();
    assert_eq!(distances, [0.0, 10.0, 20.0, 30.0]);
}
