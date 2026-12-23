use prybar_mdl::ir::{Flex, ModelIr};
use prybar_testkit::models::living;

use crate::moving::{merged, whole};
use crate::support::rig;

/// A choice that lost its last LOD is told, though it gets as many as the
/// choices that kept theirs.
#[test]
fn one_lost_lod_is_told_and_filled() {
    let mut like = rig();
    for model in like.body_parts.iter_mut().flat_map(|p| &mut p.models) {
        let Some(mut last) = model.lods.last().cloned() else {
            continue;
        };
        while model.lods.len() < 3 {
            last.switch_point += 10.0;
            model.lods.push(last.clone());
        }
    }
    let mut file = whole(&like);
    assert!(merged(&file, &like).report.warnings.is_empty());
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    let last = |n: &serde_json::Value| n["name"].as_str().is_some_and(|n| n.ends_with("/lod2"));
    assert!(nodes.iter().filter(|n| last(n)).count() > 1);
    nodes.iter_mut().find(|n| last(n)).unwrap()["name"] = "phys".into();
    let back = merged(&file, &like);
    let warned = back.report.warnings;
    assert!(warned.iter().any(|w| w.contains("LODs of ")), "{warned:?}");
    let models = back.ir.body_parts.iter().flat_map(|p| &p.models);
    assert!(models
        .filter(|m| !m.lods.is_empty())
        .all(|m| m.lods.len() == 3));
}

/// `living` with a vertex only LOD 2 draws, which a flex moves, and a
/// second body part that has that LOD too.
fn far_vertex() -> ModelIr {
    let mut like = living();
    let face = &mut like.body_parts[0].models[0];
    let (mesh, count) = (&mut face.meshes[0], face.vertices.len());
    let mut own = face.vertices[0].clone();
    own.position[0] += 50.0;
    face.vertices.push(own.clone());
    // The one mesh of the choice, so its run just grows.
    assert_eq!(mesh.vertex_count as usize, count);
    mesh.vertex_count += 1;
    face.vertex_count += 1;
    let mut delta = mesh.flexes[0].deltas[0].clone();
    delta.index = count as u16;
    mesh.flexes[0].deltas.push(delta);
    let mut far = face.lods.last().unwrap().clone();
    far.switch_point += 10.0;
    far.meshes[0].triangles = vec![[0, 1, count as u32]];
    face.lods.push(far);
    let mut body = like.body_parts[0].clone();
    body.name = "torso".into();
    body.models[0].meshes[0].flexes.clear();
    body.models[0].eyeballs.clear();
    like.body_parts.push(body);
    like
}

/// Vertices only a lost LOD drew are no edit of the shapes they move in.
#[test]
fn a_lost_lod_is_no_edited_shape() {
    let like = far_vertex();
    let mut file = whole(&like);
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    let last = |n: &serde_json::Value| {
        let name = n["name"].as_str().unwrap_or("");
        name.ends_with("/lod2") && !name.starts_with("torso")
    };
    nodes.iter_mut().find(|n| last(n)).unwrap()["name"] = "phys".into();
    let back = merged(&file, &like).ir;
    let flexes = &back.body_parts[0].models[0].meshes[0].flexes;
    let pairs = |f: &[Flex]| f.iter().filter(|f| f.partner > 0).count();
    let theirs = &like.body_parts[0].models[0].meshes[0].flexes;
    assert!(pairs(theirs) > 0);
    assert_eq!(pairs(flexes), pairs(theirs));
}
