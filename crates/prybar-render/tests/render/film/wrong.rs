use proptest::prelude::*;
use prybar_render::{Angle, Film, Kind, Options};

use super::{lift, shoot, strip};
use crate::small;

#[test]
fn what_no_film_can_show_is_refused() {
    let part = |from, till| Film {
        from,
        till,
        ..strip(3)
    };
    let grid = Options { grid: 4, ..small() };
    let cases = [
        (strip(0), small(), "Strip must be 1 to 64"),
        (strip(65), small(), "Strip must be 1 to 64"),
        (strip(36), small(), "Size 64 is too small"),
        (strip(3), grid, "Grid turns"),
        (
            part(None, Some(1.5)),
            small(),
            "From and till must be 0 to 1.00",
        ),
        (part(Some(f32::NAN), None), small(), "From and till"),
        (part(Some(0.8), Some(0.2)), small(), "From (0.8) is after"),
    ];
    let mut long = lift();
    let frame = long.animations[0].frames[0].clone();
    long.animations[0].frames = vec![frame; 60];
    for (f, o, want) in cases {
        let ir = if f.cells == Some(36) { &long } else { &lift() };
        let e = shoot(ir, &f, &o).unwrap_err();
        assert!(e.starts_with(want), "{e}");
    }
}

#[test]
fn a_sequence_without_frames_is_refused() {
    let mut empty = lift();
    empty.animations[0].frames.clear();
    let e = shoot(&empty, &strip(3), &small()).unwrap_err();
    assert!(e.contains("frames were not decoded"), "{e}");
}

fn float() -> impl Strategy<Value = f32> {
    prop_oneof![
        -9.0f32..9.0,
        Just(f32::NAN),
        Just(f32::INFINITY),
        Just(1e30),
        Just(-1e30),
        Just(0.0)
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]
    /// Broken poses, rates and events, and any times.
    #[test]
    fn hostile_motion_never_panics(
        z in prop::collection::vec(float(), 1..5),
        (fps, cycle) in (float(), float()),
        (from, till) in (prop::option::of(float()), prop::option::of(float())),
        cells in prop::option::of(0u32..6),
        gif in any::<bool>(),
    ) {
        let mut ir = lift();
        let first = ir.animations[0].frames[0].clone();
        ir.animations[0].frames = vec![first; z.len()];
        for (f, z) in ir.animations[0].frames.iter_mut().zip(&z) {
            f[0].position = [*z, 0.0, *z];
            f[0].quat[1] = *z;
        }
        ir.animations[0].fps = fps;
        ir.sequences[0].events[0].cycle = cycle;
        let f = Film { cells, from, till, trails: vec!["root".into()], gif };
        let o = Options { show: vec![Kind::Bone], ..small() };
        let _ = shoot(&ir, &f, &o);
        let _ = shoot(&ir, &f, &Options { views: vec![Angle::NegY], ..o });
    }
}
