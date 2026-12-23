//! What an export records and Blender drops by default.

use prybar_gltf::{export, Options};
use prybar_testkit::models::living;

use crate::moving::{merged, whole};
use crate::support::{rig, strip_extras, File};

/// Body groups, choices and LOD distances come from the other model when
/// the file lost its record.
#[test]
fn groups_and_distances_without_a_record() {
    let mut like = rig();
    like.body_parts.swap(0, 1);
    like.body_parts[0].models.swap(0, 1);
    let mut file = whole(&like);
    strip_extras(&mut file);
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    // As Blender lists them: by name.
    let names: Vec<String> = nodes.iter().map(|n| n["name"].to_string()).collect();
    for node in nodes {
        if let Some(all) = node.get_mut("children").and_then(|c| c.as_array_mut()) {
            all.sort_by_key(|c| names[c.as_u64().unwrap() as usize].clone());
        }
    }
    let back = merged(&file, &like).ir;
    let groups = |m: &prybar_mdl::ir::ModelIr| -> Vec<(String, Vec<String>)> {
        let part = |p: &prybar_mdl::ir::BodyPart| {
            let names = p.models.iter().map(|m| m.name.clone()).collect();
            (p.name.clone(), names)
        };
        m.body_parts.iter().map(part).collect()
    };
    assert_eq!(groups(&back), groups(&like));
    assert_eq!(prybar_gltf::switches(&back), prybar_gltf::switches(&like));
}

/// LODs an export left out do not vanish in silence.
#[test]
fn lost_lods_are_told() {
    let like = rig();
    let told = |file: &File| {
        let warnings = merged(file, &like).report.warnings;
        warnings.iter().filter(|w| w.contains("LODs")).count()
    };
    let plain = export(&like, &Options::default()).into();
    assert_eq!((told(&whole(&like)), told(&plain)), (0, 1));
    // One choice alone, while others keep theirs.
    let mut file = whole(&like);
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    let lod = |n: &serde_json::Value| n["name"].as_str().is_some_and(|n| n.contains("/lod"));
    assert!(nodes.iter().filter(|n| lod(n)).count() > 1);
    nodes.iter_mut().find(|n| lod(n)).unwrap()["name"] = "phys".into();
    assert_eq!(told(&file), 1);
}

/// A ragdoll never names a root it has no solid for.
#[test]
fn a_root_solid_that_is_gone() {
    let mut like = living();
    let mut tail = like.bones[1].clone();
    tail.name = "tail".into();
    like.bones.push(tail);
    let phy = like.physics.as_mut().unwrap();
    for (i, name) in [(1, "arm"), (2, "tail")] {
        phy.solids.push(phy.solids[0].clone());
        let mut solid = phy.blocks[0].clone();
        solid.pairs = vec![
            ("index".into(), i.to_string()),
            ("name".into(), name.into()),
        ];
        phy.blocks.insert(i, solid);
    }
    phy.blocks[3].pairs.push(("rootname".into(), "tail".into()));
    let back = merged(&whole(&living()), &like).ir.physics.unwrap();
    assert_eq!(back.solids.len(), 2);
    assert!(back.blocks.iter().all(|b| b.get("rootname").is_none()));
}

/// Too many names together are refused, as each side alone would be.
#[test]
fn too_many_shapes_together() {
    let mut like = living();
    let more = (like.flex_descs.len()..1023).map(|i| format!("f{i}"));
    like.flex_descs.extend(more);
    let mut ir = living();
    ir.flex_descs = ["base", "x", "y", "z"].map(String::from).into();
    let opts = prybar_import::Options {
        like: Some(std::sync::Arc::new(like)),
        ..Default::default()
    };
    let read = prybar_import::import(&whole(&ir).glb(), &mut prybar_import::NoFiles, &opts);
    assert!(read.unwrap_err().to_string().contains("1026 flexes"));
}
