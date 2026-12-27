use serde_json::json;

use crate::support::{read, File};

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
    prim["attributes"] = json!({ "POSITION": at, "JOINTS_0": joints, "WEIGHTS_0": weights });
    let fixes = read(&file).unwrap().report.fixes;
    assert!(fixes[0].starts_with("4 vertices"), "{fixes:?}");
}
