use prybar_render::{film, Film, Focus, NoTextures, Options, Take};

use super::{lift, side, strip};

/// Two takes are two rows at the same times; the shorter one waits at its
/// end and says so.
#[test]
fn takes_are_rows_at_the_same_times() {
    let (long, mut short) = (lift(), lift());
    short.animations[0].frames.truncate(6);
    let take = |ir, name| Take {
        ir,
        sequence: 0,
        name,
    };
    let takes = [take(&short, "old"), take(&long, "new")];
    let r = film(&takes, &strip(3), &side(), &mut NoTextures).unwrap();
    let r = r.render.report;
    let moments = r.views.iter().flat_map(|v| &v.moment);
    let said: Vec<_> = moments.map(|m| (&*m.sequence, m.frame, m.over)).collect();
    let old = [("old", 0.0, false), ("old", 5.0, false), ("old", 5.0, true)];
    assert_eq!(said[..3], old);
    let new = [
        ("new", 0.0, false),
        ("new", 5.0, false),
        ("new", 10.0, false),
    ];
    assert_eq!(said[3..], new);
    let place = |i: usize| (r.views[i].x, r.views[i].y);
    let size = r.views[0].size;
    let below = |i: usize| (place(i).0, place(i).1 + size);
    assert!((0..3).all(|i| place(i + 3) == below(i)));
}

/// The last take is the one asked for: its name, its frame. Both decide what
/// a focus is centered on.
#[test]
fn the_last_take_is_the_one_asked_for() {
    let (long, mut short) = (lift(), lift());
    short.animations[0].frames.truncate(2);
    let take = |ir, name| Take {
        ir,
        sequence: 0,
        name,
    };
    let o = Options {
        frame: 8.0,
        focus: Some(Focus::Named("root".into())),
        ..side()
    };
    let takes = [take(&short, "old"), take(&long, "new")];
    let r = film(&takes, &Film::default(), &o, &mut NoTextures).unwrap();
    let r = r.render.report;
    let frames: Vec<f32> = r
        .views
        .iter()
        .flat_map(|v| &v.moment)
        .map(|m| m.frame)
        .collect();
    assert_eq!(
        (r.sequence.as_deref(), frames),
        (Some("new"), vec![1.0, 8.0])
    );
    assert_eq!(r.views[0].center, [0.0, 0.0, 50.0]);
}
