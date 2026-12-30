//! Requests no render can honor say what to do instead.

use prybar_render::{render, Angle, Focus, NoTextures, Options};

use crate::{fixtures, small};

#[test]
fn unknown_names_list_the_known_ones() {
    let fail = |o: Options| render(&fixtures::barrel(), &o, &mut NoTextures).unwrap_err();
    let e = fail(Options {
        focus: Some(Focus::Named("nope".into())),
        ..small()
    });
    assert!(e.contains("muzzle"), "{e}");
    let e = fail(Options {
        marks: vec!["a=1,2,3@nope".parse().unwrap()],
        ..small()
    });
    assert!(e.contains("gun"), "{e}");
}

#[test]
fn options_that_make_no_sense_are_refused() {
    let base = || Options {
        views: vec![Angle::Top],
        ..small()
    };
    let bad: [fn(&mut Options); 5] = [
        |o| (o.ruler, o.views) = (true, Vec::new()),
        |o| o.grid = 2,
        |o| o.span = Some(0.0),
        |o| o.span = Some(f32::NAN),
        |o| o.views = vec![Angle::Top; 17],
    ];
    assert!(render(&fixtures::cube(), &base(), &mut NoTextures).is_ok());
    for spoil in bad {
        let mut o = base();
        spoil(&mut o);
        assert!(
            render(&fixtures::cube(), &o, &mut NoTextures).is_err(),
            "{o:?}"
        );
    }
}
