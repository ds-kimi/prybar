use glam::{DMat4, DVec3};

use super::agree::{choose, near};

const NONE: DMat4 = DMat4::IDENTITY;

/// What `choose` makes of `n` joints when `pose` moves joint `i`.
fn placed(likely: [DMat4; 2], n: usize, pose: impl Fn(usize) -> DMat4) -> DMat4 {
    let at = |i: usize| DMat4::from_translation(DVec3::X * i as f64);
    let binding: Vec<_> = (0..n).map(|i| Some(at(i))).collect();
    let posed: Vec<_> = (0..n).map(|i| pose(i) * at(i)).collect();
    choose(likely, &binding, &posed)
}

fn bend(i: usize) -> DMat4 {
    DMat4::from_rotation_z((i + 1) as f64 * 0.04)
}

/// Posed joints, up to half, do not hide what the rest agree on, whether they are
/// listed first or every so often; and a file in other units is told by
/// its size even when every joint is posed.
#[test]
fn majority_wins_wherever_it_is_listed() {
    let want = DMat4::from_translation(DVec3::X * 500.0);
    for n in [41, 68, 129] {
        let limb = placed([NONE; 2], n, |i| if i < 20 { bend(i) } else { want });
        assert!(near(&limb, &want), "{n} joints");
        let some = |i: usize| i.is_multiple_of(2);
        let controls = placed([NONE; 2], n, |i| if some(i) { bend(i) } else { want });
        assert!(near(&controls, &want), "{n} joints");
        let big = DMat4::from_scale(DVec3::splat(2.0));
        let got = placed([NONE; 2], n, |i| big * bend(i));
        assert!((got.x_axis.truncate().length() - 2.0).abs() < 1e-9);
    }
}

/// In a fully posed skeleton, neither a hand that moves as one nor a
/// scaled prop bone decides for the whole model.
#[test]
fn small_groups_do_not_win() {
    let hand = placed([NONE; 2], 64, |i| bend(if i == 38 { 37 } else { i }));
    assert_eq!(hand, NONE);
    let small = DMat4::from_scale(DVec3::splat(0.5));
    let prop = placed([NONE; 2], 64, |i| if i == 37 { small } else { bend(i) });
    assert_eq!(prop, NONE);
    // A lone joint in a pose only agrees with itself.
    assert_eq!(placed([NONE; 2], 1, bend), NONE);
    // Nor when the scene stands in for an armature off in size.
    let likely = [DMat4::from_scale(DVec3::splat(0.01)), NONE];
    let root = placed(likely, 64, |i| if i == 9 { NONE } else { bend(i) });
    assert_eq!(root, NONE);
    let hand = |i: usize| match i {
        0..3 => NONE,
        20..35 => bend(20),
        _ => bend(i),
    };
    assert_eq!(placed(likely, 64, hand), NONE);
}
