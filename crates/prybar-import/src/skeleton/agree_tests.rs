use glam::{DMat4, DVec3};

use super::agree::{choose, near};

/// What `choose` makes of `n` joints when `pose` moves joint `i`.
fn placed(n: usize, pose: impl Fn(usize) -> DMat4) -> DMat4 {
    let at = |i: usize| DMat4::from_translation(DVec3::X * i as f64);
    let binding: Vec<_> = (0..n).map(|i| Some(at(i))).collect();
    let posed: Vec<_> = (0..n).map(|i| pose(i) * at(i)).collect();
    choose([DMat4::IDENTITY; 2], &binding, &posed)
}

fn bend(i: usize) -> DMat4 {
    DMat4::from_rotation_z((i + 1) as f64 * 0.04)
}

/// Posed joints do not hide what the rest agree on, whether they are
/// listed first or every so often; and a file in other units is told by
/// its size even when every joint is posed.
#[test]
fn majority_wins_wherever_it_is_listed() {
    let want = DMat4::from_translation(DVec3::X * 500.0);
    for n in [41, 68, 129] {
        let limb = placed(n, |i| if i < 20 { bend(i) } else { want });
        assert!(near(&limb, &want), "{n} joints");
        let some = |i: usize| i.is_multiple_of(3);
        let controls = placed(n, |i| if some(i) { bend(i) } else { want });
        assert!(near(&controls, &want), "{n} joints");
        let big = DMat4::from_scale(DVec3::splat(2.0));
        let got = placed(n, |i| big * bend(i));
        assert!((got.x_axis.truncate().length() - 2.0).abs() < 1e-9);
    }
}

/// In a fully posed skeleton, neither a hand that moves as one nor a
/// scaled prop bone decides for the whole model.
#[test]
fn small_groups_do_not_win() {
    let hand = placed(64, |i| bend(if i == 38 { 37 } else { i }));
    assert_eq!(hand, DMat4::IDENTITY);
    let small = DMat4::from_scale(DVec3::splat(0.5));
    let prop = placed(64, |i| if i == 37 { small } else { bend(i) });
    assert_eq!(prop, DMat4::IDENTITY);
}
