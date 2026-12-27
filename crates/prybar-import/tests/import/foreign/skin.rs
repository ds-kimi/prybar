use crate::support::{add_joint, read, File};

/// Five bones on a vertex: the three heaviest stay and sum to one.
#[test]
fn extra_weights_are_cut_and_told() {
    let sets = [
        ([0, 1, 2, 3], [0.1, 0.3, 0.25, 0.15]),
        ([4, 0, 0, 0], [0.2, 0.0, 0.0, 0.0]),
    ];
    let mut file = File::skinned(["root", "tip"], &sets);
    file.json["nodes"][0]["children"] = serde_json::json!([]);
    for name in ["c", "d", "e"] {
        add_joint(&mut file, name);
    }
    let back = read(&file).unwrap();
    let v = &back.ir.body_parts[0].models[0].vertices[0];
    // Bones follow the tree, where c, d and e hang from the first node.
    let name = |b: u8| back.ir.bones[usize::from(b)].name.as_str();
    let bones: Vec<_> = v.weights.iter().map(|w| name(w.0)).collect();
    assert_eq!(bones, ["tip", "c", "e"]);
    assert_eq!(v.weights.iter().map(|w| w.1).sum::<f32>(), 1.0);
    assert!((v.weights[0].1 - 0.4).abs() < 1e-6);
    assert!(back.report.fixes[0].starts_with("3 vertices had more than 3 bones"));
}

#[test]
fn unweighted_vertices_follow_the_first_bone() {
    let back = read(&File::skinned(["root", "tip"], &[([1; 4], [0.0; 4])])).unwrap();
    let v = &back.ir.body_parts[0].models[0].vertices[0];
    assert_eq!(v.weights, [(0, 1.0)]);
    assert!(back.report.fixes[0].contains("no bone weight"));
}

/// A quad of four vertices, two of them on both triangles: without
/// normals each triangle reads its own copy, which is no more vertices.
#[test]
fn shared_vertices_are_counted_once() {
    let mut file = File::skinned(["root", "tip"], &[]);
    let at = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0];
    let at = file.floats(&at, "VEC3");
    let joints = file.accessor(&[0; 16], (5121, 4, "VEC4"));
    let weights = file.floats(&[0.0; 16], "VEC4");
    let indices = file.accessor(&[0, 1, 2, 0, 2, 3], (5121, 6, "SCALAR"));
    let prim = &mut file.json["meshes"][0]["primitives"][0];
    prim["indices"] = indices.into();
    prim["attributes"] =
        serde_json::json!({ "POSITION": at, "JOINTS_0": joints, "WEIGHTS_0": weights });
    let fixes = read(&file).unwrap().report.fixes;
    assert!(fixes[0].starts_with("4 vertices"), "{fixes:?}");
}

#[test]
fn joints_become_bones_with_unique_names() {
    let back = read(&File::skinned(
        ["Bone", "bone"],
        &[([1, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])],
    ));
    let back = back.unwrap();
    let bones = &back.ir.bones;
    assert_eq!(
        (bones[0].name.as_str(), bones[1].name.as_str()),
        ("Bone", "bone_2")
    );
    assert_eq!((bones[0].parent, bones[1].parent), (-1, 0));
    assert!(
        (bones[1].position[1] - 39.37008).abs() < 1e-3,
        "{:?}",
        bones[1].position
    );
    assert_eq!(back.ir.flags & 0x10, 0);
    assert_eq!(back.report.warnings.len(), 1);
}

/// A mesh without a skin that hangs from a joint moves with it.
#[test]
fn rigid_mesh_follows_the_joint_above() {
    let mut file = File::skinned(["root", "tip"], &[([0; 4], [1.0, 0.0, 0.0, 0.0])]);
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    nodes.push(serde_json::json!({ "name": "gun", "mesh": 0 }));
    nodes[2]["children"] = serde_json::json!([3]);
    let back = read(&file).unwrap();
    let gun = back.ir.body_parts.iter().find(|p| p.name == "gun").unwrap();
    let v = &gun.models[0].vertices[0];
    assert_eq!(v.weights, [(1, 1.0)]);
    assert!((v.position[2] - 39.37008).abs() < 1e-3, "{:?}", v.position);
}
