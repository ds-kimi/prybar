//! Sequences as animations: a sampled frame read back from the
//! accessors matches `prybar-scene`'s pose, and delta sequences are
//! only kept when asked.

use prybar_gltf::{export, Options};
use prybar_mdl::ir::{Animation, Pose, Sequence};
use prybar_scene::pose;

use super::{fixtures::animated, readback, validate};

#[test]
fn sampled_frame_matches_the_scene_pose() {
    let ir = animated();
    let doc = export(&ir, &Options::default());
    validate::glb(&doc, "animated");
    let anims = doc.json["animations"].as_array().unwrap();
    assert_eq!(anims.len(), 1, "delta sequence left out by default");
    let a = &anims[0];
    assert_eq!(a["name"], "swing");
    let want = pose::sample(&ir, 0, 2.0).unwrap();
    let joints = doc.json["skins"][0]["joints"].as_array().unwrap();
    for ch in a["channels"].as_array().unwrap() {
        let bone = joints
            .iter()
            .position(|j| *j == ch["target"]["node"])
            .unwrap();
        let got = readback::key_at(&doc, a, ch, 2.0 / 15.0);
        let expect = readback::expected(&want[bone], ch["target"]["path"].as_str().unwrap(), &got);
        for (g, e) in got.iter().zip(expect) {
            assert!((g - e).abs() < 1e-4, "{ch}: {got:?} vs {expect:?}");
        }
    }
}

#[test]
fn delta_sequences_are_kept_when_asked_and_none_without_flag() {
    let ir = animated();
    let all = Options {
        all_sequences: true,
        ..Options::default()
    };
    let doc = export(&ir, &all);
    validate::glb(&doc, "delta");
    assert_eq!(doc.json["animations"].as_array().unwrap().len(), 2);
    let none = Options {
        no_animations: true,
        ..Options::default()
    };
    assert!(export(&ir, &none).json["animations"].is_null());
    // The flag on the sequence alone still makes it a layer.
    let mut ir = ir;
    (ir.animations[1].flags, ir.sequences[1].flags) = (0, 4);
    let doc = export(&ir, &Options::default());
    assert_eq!(doc.json["animations"].as_array().unwrap().len(), 1);
    assert!(
        doc.notes.iter().any(|n| n.contains("delta")),
        "{:?}",
        doc.notes
    );
}

proptest::proptest! {
    /// Broken frames (NaN, short, extra), rates, anim indices and flex
    /// deltas never panic, and the GLB still builds.
    #[test]
    fn hostile_animations_and_flexes_never_panic(
        poses in proptest::collection::vec(
            proptest::collection::vec((proptest::array::uniform3(super::float()), proptest::array::uniform4(super::float())), 0..4), 0..4),
        fps in super::float(),
        flags in 0i32..8,
        anims in proptest::collection::vec(-2i16..4, 0..3),
        delta in (0u16..8, proptest::array::uniform3(super::float()), -1i32..5, -1i32..5),
    ) {
        let mut ir = animated();
        let frames = poses.into_iter().map(|f| f.into_iter().map(|(position, quat)| Pose { position, quat }).collect()).collect();
        ir.animations.push(Animation { fps, flags, frames, ..Animation::default() });
        ir.sequences.push(Sequence { name: "bad".into(), anims, flags, ..Sequence::default() });
        ir.flex_descs = vec!["a".into(), "b".into()];
        let mesh = &mut ir.body_parts[0].models[0].meshes[0];
        mesh.vertex_count = 4;
        mesh.flexes = vec![prybar_mdl::ir::Flex {
            desc: delta.2,
            partner: delta.3,
            targets: [0.0, 1.0, 1.0, 2.0],
            deltas: vec![prybar_mdl::ir::VertexDelta { index: delta.0, position: delta.1, normal: delta.1, side: 128, ..Default::default() }],
            ..Default::default()
        }];
        let all = Options { all_sequences: true, ..Options::default() };
        let doc = export(&ir, &all);
        proptest::prop_assert!(doc.glb().is_ok());
    }
}
