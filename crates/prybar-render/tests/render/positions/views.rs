//! Exact views: no perspective, the axes they claim, and the ruler.

use prybar_render::{render, Angle, Axis, Focus, NoTextures, Options, View};

use crate::{fixtures, pixel, small};

const ALL: [Angle; 6] = [
    Angle::PosX,
    Angle::NegX,
    Angle::PosY,
    Angle::NegY,
    Angle::Top,
    Angle::Bottom,
];

/// A mark lands where the edges say its coordinates are, in every view.
#[test]
fn the_edges_give_the_place_of_any_point() {
    let p = [11.0, 1.5, 4.25];
    let opts = Options {
        size: 768,
        views: ALL.to_vec(),
        marks: vec!["11,1.5,4.25".parse().unwrap()],
        focus: Some(Focus::Point([10.0, 1.0, 4.0])),
        span: Some(5.0),
        ruler: true,
        ..small()
    };
    let r = render(&fixtures::barrel(), &opts, &mut NoTextures).unwrap();
    let value = |a: &Axis| p[(a.axis as u8 - b'x') as usize];
    for v in &r.report.views {
        let (a, u, size) = (v.across.unwrap(), v.up.unwrap(), v.size as f32);
        let x = (value(&a) - a.from) / (a.to - a.from) * size + v.x as f32;
        let y = (1.0 - (value(&u) - u.from) / (u.to - u.from)) * size + v.y as f32;
        let s = &v.spots[0];
        assert!((s.x - x).abs() < 0.2 && (s.y - y).abs() < 0.2, "{v:?}");
    }
}

/// Each edge's axis, and whether it grows to the right or up.
fn ends(v: &View) -> (char, bool, char, bool) {
    let (a, u) = (v.across.unwrap(), v.up.unwrap());
    (a.axis, a.to > a.from, u.axis, u.to > u.from)
}

/// Not mirrored: from +x a person sees +Y on the right, and the cube's
/// front (-Y, red) fills the view from -y.
#[test]
fn views_are_not_mirrored() {
    let opts = Options {
        size: 256,
        views: ALL.to_vec(),
        ..small()
    };
    let mut tex = fixtures::cube_textures();
    let r = render(&fixtures::cube(), &opts, &mut tex).unwrap();
    let ends = |i: usize| ends(&r.report.views[i]);
    assert_eq!(ends(0), ('y', true, 'z', true));
    assert_eq!(ends(1), ('y', false, 'z', true));
    assert_eq!(ends(2), ('x', false, 'z', true));
    assert_eq!(ends(5), ('x', true, 'y', false));
    let (front, back) = (&r.report.views[3], &r.report.views[2]);
    let mid = |v: &View| pixel(&r.image, v.x + v.size / 2, v.y + v.size / 2);
    let (f, b) = (mid(front), mid(back));
    assert!(
        f[0] > 100 && f[2] == 0 && b[2] > 100 && b[0] == 0,
        "{f:?} {b:?}"
    );
}

/// Any zoom and place draws without a panic or an endless ruler.
#[test]
fn extreme_spans_and_places_are_fine() {
    for span in [0.001, 0.37, 1e6] {
        for at in [[0.0; 3], [9e6, -9e6, 9e6], [20.0, 1.0, 4.0]] {
            let o = Options {
                views: vec![Angle::PosX, Angle::Free, Angle::Bottom],
                show: prybar_render::Kind::ALL.to_vec(),
                focus: Some(Focus::Point(at)),
                span: Some(span),
                ruler: true,
                ..small()
            };
            render(&fixtures::barrel(), &o, &mut NoTextures).unwrap();
        }
    }
}
