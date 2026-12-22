use super::glb;
use crate::gltf::compare::diff;
use crate::gltf::read::Scene;
use serde_json::json;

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
fn a_flipped_normal_is_only_forgiven_on_a_two_sided_sheet() {
    let a = Scene::read(&glb(3.0)).unwrap();
    let mut b = a.clone();
    b.pieces[0].used[2].normal *= -1.0;
    assert_eq!(diff(&a, &b).len(), 1);
    let mut sheet = glb(3.0);
    // The same three corners again, wound the other way.
    let first: Vec<u8> = [0u32, 2, 1].iter().flat_map(|i| i.to_le_bytes()).collect();
    let at = sheet.bin.len();
    sheet.bin.extend_from_within(0..12);
    sheet.bin.extend(first);
    sheet.json["bufferViews"][0] = json!({ "byteOffset": at, "byteLength": 24 });
    sheet.json["accessors"][0]["count"] = 6.into();
    let a = Scene::read(&sheet).unwrap();
    let mut b = a.clone();
    b.pieces[0].used[2].normal *= -1.0;
    assert!(diff(&a, &b).is_empty());
}
