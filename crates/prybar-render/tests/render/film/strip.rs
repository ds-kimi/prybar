use prybar_render::{Angle, Film, Focus, Options};

use super::{lift, shoot, strip};
use crate::small;

/// Even times from the first frame to the last, the event on the nearest.
#[test]
fn cells_are_even_and_carry_their_events() {
    let r = shoot(&lift(), &strip(6), &small()).unwrap().render.report;
    let cells: Vec<_> = r.views.iter().map(|v| v.moment.clone().unwrap()).collect();
    let times: Vec<f32> = cells.iter().map(|m| m.t).collect();
    assert_eq!(times, [0.0, 0.2, 0.4, 0.6, 0.8, 1.0]);
    assert_eq!((cells[3].frame, cells[5].over), (6.0, false));
    let fired: Vec<usize> = cells.iter().map(|m| m.events.len()).collect();
    assert_eq!(fired, [0, 0, 0, 1, 0, 0]);
    let e = &cells[3].events[0];
    assert_eq!((e.t, e.event.as_str()), (0.52, "Lift.Ding"));
}

/// The same camera in each cell: what moves in the model moves in the
/// picture, and all of the motion is in view.
#[test]
fn one_camera_frames_the_whole_motion() {
    let o = Options {
        size: 256,
        views: vec![Angle::NegY],
        marks: vec!["top=0,0,10@root".parse().unwrap()],
        show: vec![prybar_render::Kind::Bone],
        ..small()
    };
    let r = shoot(&lift(), &strip(4), &o).unwrap().render.report;
    assert_eq!(r.bounds_max[2] - r.bounds_min[2], 120.0);
    let y = |i: usize| r.views[i].spots[1].y - r.views[i].y as f32;
    let first = r.views[0].up.unwrap();
    assert!(r.views.iter().all(|v| v.up == Some(first)));
    assert!(first.from < -10.0 && first.to > 110.0);
    // 30, 40 and 30 units up, as frames are whole.
    let scale = r.views[0].size as f32 / (first.to - first.from);
    let up = [y(0) - y(1), y(1) - y(2), y(2) - y(3)];
    for (got, want) in up.into_iter().zip([30.0, 40.0, 30.0]) {
        assert!((got - want * scale).abs() < 0.3, "{up:?} {scale}");
    }
}

/// A named focus is the middle of its path.
#[test]
fn a_focus_does_not_follow() {
    let o = Options {
        focus: Some(Focus::Named("root".into())),
        ..small()
    };
    let r = shoot(&lift(), &strip(3), &o).unwrap().render.report;
    assert!(r.views.iter().all(|v| v.center == [0.0, 0.0, 50.0]));
}

#[test]
fn a_part_has_no_more_cells_than_frames() {
    let part = Film {
        from: Some(0.3),
        till: Some(0.5),
        ..strip(9)
    };
    let r = shoot(&lift(), &part, &small()).unwrap().render.report;
    let frames: Vec<f32> = r
        .views
        .iter()
        .flat_map(|v| &v.moment)
        .map(|m| m.frame)
        .collect();
    assert_eq!(frames, [3.0, 4.0, 5.0]);
    assert!(r.notes.iter().any(|n| n.starts_with("Only 3 frames")));
}
