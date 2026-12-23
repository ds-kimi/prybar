use glam::{Quat, Vec3};
use prybar_gltf::export;
use prybar_mdl::ir::{ModelIr, Pose};
use prybar_scene::pose;
use prybar_testkit::models::{animated, living};

use super::whole;
use crate::support::read;

/// Stored frames, bone by bone. Quaternions compare as turns.
pub fn same_frames(what: &str, a: &[Vec<Pose>], b: &[Vec<Pose>]) {
    assert_eq!(a.len(), b.len(), "{what}");
    for (f, (x, y)) in a.iter().zip(b).enumerate() {
        assert_eq!(x.len(), y.len(), "{what} frame {f}");
        for (p, q) in x.iter().zip(y) {
            let moved = Vec3::from_array(p.position).distance(Vec3::from_array(q.position));
            let (r, s) = (Quat::from_array(p.quat), Quat::from_array(q.quat));
            let turned = 1.0 - r.normalize().dot(s.normalize()).abs();
            assert!(
                moved < 1e-3 && turned < 1e-6,
                "{what} frame {f}: {p:?} {q:?}"
            );
        }
    }
}

/// Names, rates, frame counts and every frame as the MDL stores them:
/// roots turned, layers as offsets.
#[test]
fn sequences_come_back() {
    let ir = living();
    let back = read(&whole(&ir)).unwrap();
    assert_eq!(back.report.warnings, [""; 0]);
    assert!(!back.made_idle);
    let names = |m: &ModelIr| -> Vec<_> { m.sequences.iter().map(|s| s.name.clone()).collect() };
    assert_eq!(names(&ir), names(&back.ir));
    for (i, (a, b)) in ir.sequences.iter().zip(&back.ir.sequences).enumerate() {
        assert_eq!((a.flags, &a.activity_name), (b.flags, &b.activity_name));
        let (x, y) = (pose::animation(&ir, i), pose::animation(&back.ir, i));
        let (x, y) = (x.unwrap(), y.unwrap());
        assert_eq!(
            (x.fps, x.flags, y.frame_count),
            (y.fps, y.flags, 3),
            "{}",
            a.name
        );
        same_frames(&a.name, &x.frames, &y.frames);
    }
}

/// Our importer must not add a quarter turn of its own: the QC writer's
/// roots stand as the reference mesh does.
#[test]
fn roots_face_the_same_way_at_frame_0() {
    let ir = animated();
    let back = read(&export(&ir, &Default::default()).into()).unwrap().ir;
    let (a, b) = (
        &ir.animations[0].frames[0][0],
        &back.animations[0].frames[0][0],
    );
    assert!((a.quat[2] - b.quat[2]).abs() < 1e-6 && (a.quat[3] - b.quat[3]).abs() < 1e-6);
    let shown = pose::frame(&back.bones, &back.animations[0], 0, false).unwrap();
    assert!(shown[0].quat[3].abs() > 1.0 - 1e-6, "{:?}", shown[0]);
}

/// A model without animations still compiles.
#[test]
fn a_bind_pose_is_made_up() {
    let mut ir = living();
    (ir.sequences, ir.animations) = Default::default();
    let back = read(&whole(&ir)).unwrap();
    assert!(back.made_idle);
    assert_eq!(back.ir.sequences[0].name, "idle");
    // It would hide the `idle` of an included model.
    let shared = prybar_mdl::ir::IncludeModel {
        path: "models/shared.mdl".into(),
        ..Default::default()
    };
    ir.include_models = vec![shared];
    let names = read(&whole(&ir)).unwrap().ir.sequences;
    assert_eq!(names[0].name, "prybar_bind_pose");
    let shown = pose::frame(&back.ir.bones, &back.ir.animations[0], 0, false).unwrap();
    for (bone, pose) in ir.bones.iter().zip(&shown) {
        let moved = Vec3::from_array(bone.position).distance(Vec3::from_array(pose.position));
        assert!(moved < 1e-4, "{}", bone.name);
    }
}
