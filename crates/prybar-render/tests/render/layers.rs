//! Alpha modes, the grid sheet and posing.

use prybar_render::{render, Alpha, NoTextures, Options};

use super::{fixtures, pixel, small};

#[test]
fn alpha_test_cuts_out_and_translucency_blends() {
    let ir = fixtures::cube();
    let mut map = fixtures::Map::default();
    for m in 0..3 {
        fixtures::with(&mut map, m, [255, 255, 255, 0], Alpha::Mask(0.5));
    }
    let out = render(&ir, &small(), &mut map).unwrap();
    assert!(out.image.rgba.iter().all(|&c| c == 0));
    assert_eq!(out.report.views[0].drawn, 0);
    for m in 0..3 {
        fixtures::with(&mut map, m, [255, 255, 255, 128], Alpha::Blend);
    }
    let out = render(&ir, &small(), &mut map).unwrap();
    let [_, _, _, a] = pixel(&out.image, 32, 32);
    // Two faces stacked at half alpha each: 1 - 0.5 * 0.5.
    assert!((180..=200).contains(&a), "{a}");
}

#[test]
fn grid_turns_the_camera_and_lays_out_cells() {
    let ir = fixtures::cube();
    let opts = Options {
        size: 128,
        grid: 4,
        ..small()
    };
    let out = render(&ir, &opts, &mut fixtures::cube_textures()).unwrap();
    assert_eq!((out.image.width, out.image.height), (128, 128));
    let yaws: Vec<f32> = out.report.views.iter().map(|v| v.yaw).collect();
    assert_eq!(yaws, [0.0, 90.0, 180.0, -90.0]);
    let cells: Vec<(u32, u32, u32)> = out
        .report
        .views
        .iter()
        .map(|v| (v.x, v.y, v.size))
        .collect();
    assert_eq!(cells, [(0, 0, 64), (64, 0, 64), (0, 64, 64), (64, 64, 64)]);
    assert!(pixel(&out.image, 32, 32)[0] > 100);
    assert!(pixel(&out.image, 32, 96)[2] > 100);
}

#[test]
fn a_sequence_frame_poses_the_model() {
    let ir = fixtures::sliding_cube();
    let opts = Options {
        sequence: Some(0),
        frame: 7.0,
        ..small()
    };
    let out = render(&ir, &opts, &mut NoTextures).unwrap();
    assert_eq!(out.report.bounds_min[2], 90.0);
    assert_eq!(out.report.frame, Some(1.0), "clamped to the last frame");
    assert_eq!(out.report.sequence.as_deref(), Some("slide"));
    let bad = Options {
        sequence: Some(3),
        ..small()
    };
    assert!(render(&ir, &bad, &mut NoTextures)
        .unwrap_err()
        .contains("Sequence 3"));
}

#[test]
fn a_sequence_without_frames_draws_the_bind_pose_with_a_note() {
    let mut ir = fixtures::sliding_cube();
    ir.animations[0].frames.clear();
    let opts = Options {
        sequence: Some(0),
        ..small()
    };
    let out = render(&ir, &opts, &mut NoTextures).unwrap();
    assert_eq!((out.report.bounds_min[2], out.report.frame), (-10.0, None));
    let want = "Sequence slide cannot pose the model: its frames were not decoded";
    assert!(
        out.report.notes.iter().any(|n| n.starts_with(want)),
        "{:?}",
        out.report.notes
    );
}
