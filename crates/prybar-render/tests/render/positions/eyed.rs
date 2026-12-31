//! What `eye` cannot be asked, and what goes past it.

use prybar_render::{render, Angle, NoTextures, Options};

use crate::{fixtures, pixel, small};

/// It has no ruler and is no direction, though an attachment may be `eye`.
#[test]
fn it_is_no_exact_view() {
    let o = Options {
        views: vec![Angle::Eye(54)],
        ruler: true,
        ..small()
    };
    let e = render(&fixtures::cube(), &o, &mut NoTextures).unwrap_err();
    assert!(e.contains("exact view"), "{e}");
    assert!("m=0,0,0:eye".parse::<prybar_render::Mark>().is_err());
    let toward: prybar_render::Toward = "eye".parse().unwrap();
    assert_eq!(toward, prybar_render::Toward::Along("eye".into()));
}

/// The cube goes past the eye: the part ahead of it is drawn, all around.
#[test]
fn what_goes_past_the_eye_is_cut_not_left_out() {
    let mut ir = fixtures::cube();
    for v in ir.body_parts.iter_mut().flat_map(|p| &mut p.models) {
        for v in &mut v.vertices {
            v.position[1] = v.position[1] * 4.0 - 20.0;
            v.position[2] -= 12.0;
        }
    }
    let o = Options {
        size: 128,
        views: vec![Angle::Eye(54)],
        ..small()
    };
    let r = render(&ir, &o, &mut NoTextures).unwrap();
    // Straight down at the lower edge its top runs under the eye.
    let (edge, sky) = (pixel(&r.image, 64, 120), pixel(&r.image, 64, 4));
    assert_ne!(edge, sky);
}
