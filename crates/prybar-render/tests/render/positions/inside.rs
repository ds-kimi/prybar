//! Seeing into a model, and its shape without its textures.

use prybar_render::{render, Alpha, Angle, Focus, NoTextures, Options, State};

use crate::fixtures::{barrel, cube, with, Map};
use crate::{pixel, small};

/// The end of the bore is hidden from the side until the view starts
/// there.
#[test]
fn a_slice_opens_the_model() {
    let state = |slice| {
        let opts = Options {
            views: vec![Angle::NegY, Angle::Free],
            marks: vec!["end=14.1,1,4".parse().unwrap()],
            focus: Some(Focus::Named("end".into())),
            slice,
            ..small()
        };
        let r = render(&barrel(), &opts, &mut NoTextures).unwrap();
        r.report
            .views
            .iter()
            .map(|v| v.spots[0].state)
            .collect::<Vec<_>>()
    };
    assert_eq!(state(None), [State::Hidden; 2]);
    assert_eq!(state(Some(0.0)), [State::Visible; 2]);
    assert_eq!(state(Some(5.0)), [State::Hidden; 2]);
    // Cut away whole, or a cut far in front of it: no panic.
    state(Some(-1e6));
    state(Some(1e6));
}

#[test]
fn plain_ignores_a_black_texture() {
    let mut map = Map::default();
    (0..3).for_each(|m| with(&mut map, m, [0, 0, 0, 255], Alpha::Opaque));
    let mut mid = |plain| {
        let r = render(&cube(), &Options { plain, ..small() }, &mut map).unwrap();
        pixel(&r.image, 32, 32)[0]
    };
    assert_eq!(mid(false), 0);
    assert!(mid(true) > 120);
}
