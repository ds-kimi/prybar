use super::glb;
use crate::gltf::read::Scene;
use serde_json::json;

#[test]
fn reads_mesh_bind_pose_and_keys() {
    let s = Scene::read(&glb(3.0)).unwrap();
    let p = &s.pieces[0];
    assert_eq!((p.used.len(), p.stored, p.triangles), (3, 3, 1));
    // One meter is 39.37 inches; the skin leaves the mesh where it is.
    assert!((p.max.x - 1.0 / 0.0254).abs() < 1e-6, "{:?}", p.max);
    assert!((s.joints[0].bind.w_axis.x - 3.0 / 0.0254).abs() < 1e-6);
    let track = s.clips[0].tracks.values().next().unwrap();
    assert_eq!(track.sample(0.5), Some(vec![3.0, 1.0, 0.0]));
    assert_eq!(track.sample(9.0), Some(vec![3.0, 2.0, 0.0]));
}

#[test]
fn a_short_buffer_is_an_error() {
    let mut g = glb(1.0);
    g.bin.truncate(60);
    assert!(Scene::read(&g).is_err());
}

#[test]
fn reads_sparse_and_absent_shape_key_data() {
    let mut g = glb(0.0);
    let at = g.bin.len();
    g.bin.extend(2u32.to_le_bytes());
    g.bin
        .extend([0.0f32, 1.0, 0.0].iter().flat_map(|f| f.to_le_bytes()));
    let view = |from: usize, len: usize| json!({ "byteOffset": from, "byteLength": len });
    let views = g.json["bufferViews"].as_array_mut().unwrap();
    let first = views.len();
    views.extend([view(at, 4), view(at + 4, 12)]);
    let zeros = json!({ "componentType": 5126, "count": 3, "type": "VEC3" });
    let mut sparse = zeros.clone();
    sparse["sparse"] = json!({ "count": 1,
        "indices": { "bufferView": first, "componentType": 5125 },
        "values": { "bufferView": first + 1 } });
    let accessors = g.json["accessors"].as_array_mut().unwrap();
    let n = accessors.len();
    accessors.extend([zeros, sparse]);
    g.json["meshes"][0]["primitives"][0]["targets"] =
        json!([{ "POSITION": n }, { "POSITION": n + 1 }]);
    let s = Scene::read(&g).unwrap();
    let used = &s.pieces[0].used;
    assert!(used[0].shapes.is_empty() && used[1].shapes.is_empty());
    let (key, by) = used[2].shapes[0];
    assert_eq!((used[2].shapes.len(), key), (1, 1));
    assert!((by.y - 1.0 / 0.0254).abs() < 1e-6, "{by}");
}
