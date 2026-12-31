//! `eye`: what the player sees of a view model.

use prybar_render::{render, Angle, NoTextures, Options};

use crate::{fixtures, small};

fn spot(fov: u8, at: &str) -> (f32, f32) {
    let o = Options {
        size: 256,
        views: vec![Angle::Eye(fov)],
        marks: vec![format!("m={at}").parse().unwrap()],
        ..small()
    };
    let r = render(&fixtures::cube(), &o, &mut NoTextures).unwrap();
    let v = &r.report.views[0];
    let s = &v.spots[0];
    (
        (s.x - v.x as f32) / v.size as f32,
        (s.y - v.y as f32) / v.size as f32,
    )
}

/// The eye is at 0,0,0 and looks along -Y, so -X is right; twice as far is
/// half as far from the middle.
#[test]
fn it_sees_as_the_player() {
    let (x, y) = spot(54, "-10,-40,5");
    assert!(x > 0.5 && y < 0.5, "{x} {y}");
    let (far, _) = spot(54, "-10,-80,5");
    assert!(((x - 0.5) - 2.0 * (far - 0.5)).abs() < 0.01, "{x} {far}");
    // At its edge: half the width is tan(27) * 4 / 3 of the way ahead.
    let edge = 27f32.to_radians().tan() * 4.0 / 3.0;
    let (x, _) = spot(54, &format!("{},-100,0", -99.0 * edge));
    assert!((x - 0.995).abs() < 0.01, "{x}");
    let (wide, _) = spot(90, "-10,-40,5");
    assert!(wide < 0.7, "{wide}");
}

#[test]
fn its_width_is_read_and_checked() {
    assert_eq!("eye".parse(), Ok(Angle::Eye(54)));
    assert_eq!("eye:62".parse(), Ok(Angle::Eye(62)));
    for bad in ["eye:9", "eye:121", "eye:", "eye:x"] {
        assert!(bad.parse::<Angle>().is_err(), "{bad}");
    }
}
