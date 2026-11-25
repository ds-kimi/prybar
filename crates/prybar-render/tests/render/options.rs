//! Options checks, determinism and degenerate models.

use prybar_render::{render, NoTextures, Options, Pick};

use super::{fixtures, small};

#[test]
fn options_out_of_range_are_refused() {
    let ir = fixtures::cube();
    for opts in [
        Options { size: 8, ..small() },
        Options {
            size: 5000,
            ..small()
        },
        Options { grid: 0, ..small() },
        Options {
            size: 40,
            grid: 9,
            ..small()
        },
        Options {
            grid: 17,
            ..small()
        },
        Options {
            yaw: f32::NAN,
            ..small()
        },
    ] {
        assert!(render(&ir, &opts, &mut NoTextures).is_err(), "{opts:?}");
    }
}

#[test]
fn the_same_input_gives_the_same_pixels() {
    let ir = fixtures::sphere(12, 16);
    let a = render(&ir, &Options::default(), &mut NoTextures).unwrap();
    let b = render(&ir, &Options::default(), &mut NoTextures).unwrap();
    assert!(a.image == b.image && a.report == b.report);
    assert_eq!((a.image.width, a.report.triangles), (1024, 12 * 16 * 2));
}

/// The parser's sample lies on a line: nothing covers a pixel, which is
/// an empty picture, not an error.
#[test]
fn a_flat_model_renders_empty() {
    let opts = Options {
        size: 64,
        ..Options::default()
    };
    let out = render(&fixtures::sample(), &opts, &mut NoTextures).unwrap();
    assert_eq!(out.report.views[0].drawn, 0);
    assert!(out.image.rgba.iter().all(|&c| c == 0));
}

#[test]
fn picks_the_model_does_not_have_are_refused() {
    let ir = fixtures::cube();
    let pick = |skin, lod, body: Vec<usize>| Options {
        pick: Pick { body, skin, lod },
        ..small()
    };
    let cases = [
        (pick(1, 0, vec![]), "Skin 1 does not exist; the model has 1"),
        (
            pick(0, 1, vec![]),
            "LOD 1 does not exist; the picked body groups have 1",
        ),
        (
            pick(0, 0, vec![1]),
            "Body part 0 (body) has 1 choices; 1 does not exist",
        ),
        (
            pick(0, 0, vec![0, 0]),
            "2 body group choices given; the model has 1 body parts",
        ),
    ];
    for (opts, want) in cases {
        let got = render(&ir, &opts, &mut NoTextures).unwrap_err();
        assert!(got.starts_with(want), "{got}");
    }
}
