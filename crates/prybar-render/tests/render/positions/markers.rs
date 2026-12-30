//! Marked positions: where they are, on the picture and in numbers.

use prybar_render::{render, Angle, Focus, Kind, NoTextures, Options, State};

use crate::{fixtures, pixel, small};

fn near(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-3)
}

#[test]
fn an_attachment_goes_through_its_bone() {
    let opts = Options {
        show: vec![Kind::Attachment, Kind::Origin, Kind::Bone],
        ..small()
    };
    let r = render(&fixtures::barrel(), &opts, &mut NoTextures).unwrap();
    let m = &r.report.markers;
    assert!(near(m[0].position, [20.0, 1.0, 5.0]), "{:?}", m[0]);
    assert!(near(m[0].axes.unwrap()[0], [1.0, 0.0, 0.0]), "{:?}", m[0]);
    assert!(near(m[0].local.unwrap(), [-2.0, -18.0, 1.0]));
    assert_eq!(m[1].position, [0.0; 3]);
    assert!(near(m[2].position, [2.0, 3.0, 4.0]), "{:?}", m[2]);
}

/// Seen down the bore its end is in view; from the side the barrel is
/// in front of it, and a mark far off says which way it is.
#[test]
fn a_mark_is_visible_hidden_or_outside() {
    let at = |s: &str| s.parse().unwrap();
    let opts = Options {
        size: 256,
        views: vec![Angle::PosX, Angle::NegY],
        marks: vec![at("end=14.1,1,4"), at("up=20,1,400")],
        focus: Some(Focus::Named("END".into())),
        span: Some(4.0),
        ..small()
    };
    let r = render(&fixtures::barrel(), &opts, &mut NoTextures).unwrap();
    let [front, side] = &r.report.views[..] else {
        panic!("{:?}", r.report.views);
    };
    assert_eq!(front.spots[0].state, State::Visible);
    assert_eq!(side.spots[0].state, State::Hidden);
    assert_eq!((front.spots[0].x, front.spots[0].y), (64.0, 64.0));
    assert_eq!((side.spots[0].x, side.spots[0].y), (192.0, 64.0));
    assert_eq!(front.spots[1].state, State::Outside);
    assert_eq!(front.spots[1].toward.as_deref(), Some("up"));
    assert_eq!(pixel(&r.image, 64, 64), [255, 70, 70, 255]);
}

/// The posed bone carries its marker along.
#[test]
fn markers_follow_the_sequence() {
    let opts = Options {
        sequence: Some(0),
        frame: 1.0,
        show: vec![Kind::Bone],
        ..small()
    };
    let r = render(&fixtures::sliding_cube(), &opts, &mut NoTextures).unwrap();
    assert!(near(r.report.markers[0].position, [0.0, 0.0, 100.0]));
}
