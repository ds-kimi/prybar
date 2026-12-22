use prybar_import::{Error, MAX_BONES, MAX_VERTICES};
use serde_json::json;

use crate::support::{add_joint, read, File};

fn over(file: &File) -> String {
    match read(file) {
        Err(Error::Limit(why)) => why,
        other => panic!("{:?}", other.map(|b| b.report)),
    }
}

#[test]
fn too_many_bones_are_refused_with_the_count() {
    let mut file = File::skinned(["root", "tip"], &[([0; 4], [1.0, 0.0, 0.0, 0.0])]);
    file.json["nodes"][0]["children"] = json!([]);
    (2..MAX_BONES).for_each(|i| add_joint(&mut file, &format!("b{i}")));
    let back = read(&file).unwrap();
    let bones = &back.report.limits[0];
    assert_eq!((bones.what, bones.used, bones.max), ("bones", 128, 128));
    for name in ["one more", "and another"] {
        add_joint(&mut file, name);
        assert!(over(&file).contains("Source allows 128"));
    }
}

#[test]
fn too_many_vertices_name_the_choice() {
    let mut file = File::triangle();
    let count = MAX_VERTICES + 3;
    let at: Vec<f32> = (0..count)
        .flat_map(|i| [i as f32, (i % 7) as f32, 0.0])
        .collect();
    let at = file.floats(&at, "VEC3");
    file.json["meshes"][0]["primitives"][0]["attributes"]["POSITION"] = at.into();
    assert!(over(&file).contains("cube/cube has more than 65535 vertices"));
}

#[test]
fn too_many_objects_and_materials() {
    let mut file = File::triangle();
    let prim = file.json["meshes"][0]["primitives"][0].clone();
    let materials: Vec<_> = (0..33)
        .map(|i| json!({ "name": format!("m{i}") }))
        .collect();
    file.json["materials"] = json!(materials);
    let prims = (0..33).map(|i| {
        let mut p = prim.clone();
        p["material"] = json!(i);
        p
    });
    file.json["meshes"][0]["primitives"] = prims.collect();
    assert!(over(&file).contains("33 materials"));
    let mut file = File::triangle();
    let nodes: Vec<_> = (0..33)
        .map(|_| json!({ "name": "cube", "mesh": 0 }))
        .collect();
    file.json["nodes"] = json!(nodes);
    file.json["scenes"][0]["nodes"] = (0..33).collect();
    assert!(over(&file).contains("33 body parts"));
}
