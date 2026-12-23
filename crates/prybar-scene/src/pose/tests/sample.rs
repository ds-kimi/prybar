use glam::Mat4;
use prybar_mdl::ir::Pose;

use super::fixtures::rig;
use crate::pose::*;

#[test]
fn sample_blends_local_poses_and_matches_clip() {
    let ir = rig(0);
    let half = sample(&ir, 0, 0.5).unwrap();
    assert!((half[1].position[2] - 2.0).abs() < 1e-5, "{half:?}");
    // The root is turned back from animation space onto its bind pose.
    let root = glam::Quat::from_array(half[0].quat);
    assert!(root.abs_diff_eq(glam::Quat::IDENTITY, 1e-5), "{root}");
    let world = compose(&ir.bones, &half);
    let clip = Clip::new(&ir, 0).unwrap();
    assert!(world[1].abs_diff_eq(clip.at(0.05)[1], 1e-4));
    // Past the end, before the start and NaN all clamp.
    assert_eq!(sample(&ir, 0, 99.0), sample(&ir, 0, 1.0));
    assert_eq!(sample(&ir, 0, f32::NAN), sample(&ir, 0, -3.0));
    assert_eq!(sample(&ir, 0, f32::INFINITY), sample(&ir, 0, 1.0));
    assert!(sample(&ir, 4, 0.0).is_none());
}

#[test]
fn compose_tolerates_short_or_broken_poses() {
    let ir = rig(0);
    let broken = vec![Pose {
        position: [f32::NAN; 3],
        quat: [0.0; 4],
    }];
    let world = compose(&ir.bones, &broken);
    // The broken root falls back to identity, the uncovered child keeps
    // its bind pose one unit up.
    let up = Mat4::from_translation(glam::Vec3::Z);
    assert_eq!(world, vec![Mat4::IDENTITY, up]);
    assert_eq!(animation(&ir, 0).map(|a| a.frames.len()), Some(2));
    // A NaN key in the next frame does not reach the current one.
    let mut ir = ir;
    ir.animations[0].frames[1][1].position = [f32::NAN, 0.0, 0.0];
    let at = sample(&ir, 0, 0.0).unwrap();
    assert_eq!(at[1].position, [0.0, 0.0, 1.0]);
}

#[test]
fn delta_frames_add_onto_bind_in_the_engine_order() {
    let mut ir = rig(0);
    let (h, turn) = (
        std::f32::consts::FRAC_1_SQRT_2,
        glam::Quat::from_rotation_x(0.5),
    );
    ir.bones[1].quat = [0.0, 0.0, h, h];
    ir.animations[0].flags = 0x0004;
    ir.sequences[0].flags |= 0x0004;
    for f in &mut ir.animations[0].frames {
        f[1].quat = turn.to_array();
    }
    let bind = glam::Quat::from_array(ir.bones[1].quat);
    let at =
        |ir: &prybar_mdl::ir::ModelIr| glam::Quat::from_array(sample(ir, 0, 0.0).unwrap()[1].quat);
    // predelta (no STUDIO_POST): delta first, as QuaternionSM.
    assert!(at(&ir).abs_diff_eq(turn * bind, 1e-5));
    ir.sequences[0].flags |= 0x0010;
    assert!(at(&ir).abs_diff_eq(bind * turn, 1e-5));
    // Position offsets add onto the bind position (1 + 1).
    assert!((sample(&ir, 0, 0.0).unwrap()[1].position[2] - 2.0).abs() < 1e-5);
}
