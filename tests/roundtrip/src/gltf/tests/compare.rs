use super::glb;
use crate::gltf::compare::diff;
use crate::gltf::read::{Scene, Track};
use glam::DVec3;

#[test]
fn a_moved_bone_and_a_lost_animation_are_reported() {
    let a = Scene::read(&glb(3.0)).unwrap();
    assert!(diff(&a, &a).is_empty());
    let moved = diff(&a, &Scene::read(&glb(3.5)).unwrap());
    assert!(moved[0].starts_with("bone hip"), "{moved:?}");
    assert!(moved[1].starts_with("animation walk"), "{moved:?}");
    let mut b = a.clone();
    b.clips.clear();
    assert_eq!(diff(&a, &b).len(), 1);
}

#[test]
fn one_lost_normal_is_forgiven_but_flipped_normals_are_not() {
    let a = Scene::read(&glb(3.0)).unwrap();
    let mut b = a.clone();
    b.pieces[0].used[2].normal *= -1.0;
    assert!(diff(&a, &b).is_empty());
    b.pieces[0].used[1].normal *= -1.0;
    let found = diff(&a, &b);
    assert!(found[0].contains("2 lost normals"), "{found:?}");
}

#[test]
fn lost_weights_shapes_and_skins_are_reported() {
    let mut a = Scene::read(&glb(3.0)).unwrap();
    let piece = &mut a.pieces[0];
    piece.used[1].bones = vec![(0, 0.6), (1, 0.4)];
    piece.used[1].shapes = vec![(2, DVec3::X)];
    piece.skins.insert(["a", "skin1", "b"].map(str::to_owned));
    let mut b = a.clone();
    // The same weights in another order are the same weights.
    b.pieces[0].used[1].bones.reverse();
    assert!(diff(&a, &b).is_empty());
    b.pieces[0].used[1].bones.pop();
    assert_eq!(diff(&a, &b).len(), 1);
    b = a.clone();
    b.pieces[0].used[1].shapes.clear();
    assert_eq!(diff(&a, &b).len(), 1);
    b = a.clone();
    b.pieces[0].skins.clear();
    assert_eq!(diff(&a, &b).len(), 1);
}

#[test]
fn held_keys_and_broken_keys_are_reported() {
    let a = Scene::read(&glb(3.0)).unwrap();
    let with = |edit: fn(&mut Track)| {
        let mut b = a.clone();
        b.clips[0].tracks.values_mut().for_each(edit);
        diff(&a, &b).len()
    };
    assert_eq!(with(|_| ()), 0);
    assert_eq!(with(|t| t.step = true), 1);
    assert_eq!(with(|t| t.values[1] = f64::NAN), 1);
}
