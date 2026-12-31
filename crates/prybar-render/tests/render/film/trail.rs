use prybar_render::{Film, Options};

use super::{lift, shoot, side};

fn trail(name: &str) -> Film {
    Film {
        trails: vec![name.into()],
        ..Film::default()
    }
}

/// 100 units in a second, evenly.
#[test]
fn a_trail_has_places_and_speeds() {
    let r = shoot(&lift(), &trail("ROOT"), &side()).unwrap();
    let t = &r.render.report.trails[0];
    assert_eq!((t.length, t.ticks.len()), (100.0, 11));
    assert_eq!((t.ticks[3].t, t.ticks[3].position), (0.3, [0.0, 0.0, 30.0]));
    let even = |s: f32| (s - 100.0).abs() < 0.01;
    assert!(t.ticks.iter().all(|t| even(t.speed)), "{:?}", t.ticks);
    assert!(even(t.fastest.unwrap().speed));
}

/// Drawn where the edges say it goes, also where no model is.
#[test]
fn a_trail_is_on_the_picture() {
    let r = shoot(&lift(), &trail("root"), &side()).unwrap().render;
    let v = &r.report.views[0];
    let up = v.up.unwrap();
    let y = (1.0 - (75.0 - up.from) / (up.to - up.from)) * v.size as f32;
    let px = |x: u32| crate::pixel(&r.image, x, y as u32);
    let red = (126..=130).any(|x| px(x) == [255, 90, 40, 255]);
    assert!(red, "{:?}", (126..=130).map(px).collect::<Vec<_>>());
}

/// A point held by a bone goes with it; one that holds still has no speed.
#[test]
fn marks_have_trails_and_bare_points_do_not() {
    let o = Options {
        marks: vec!["tip=5,0,10@root".parse().unwrap()],
        ..side()
    };
    let r = shoot(&lift(), &trail("tip"), &o).unwrap();
    let t = &r.render.report.trails[0];
    assert_eq!((t.length, t.ticks[10].position), (100.0, [5.0, 0.0, 110.0]));
    let e = shoot(&lift(), &trail("1,2,3"), &o).unwrap_err();
    assert!(e.contains("does not move"), "{e}");
    let e = shoot(&lift(), &trail("nope"), &o).unwrap_err();
    assert!(e.contains("`nope` not found"), "{e}");
}
