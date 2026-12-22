use super::glb;
use crate::gltf::read::Scene;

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
