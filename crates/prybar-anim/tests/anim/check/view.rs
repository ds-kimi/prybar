use super::{arms::arms, found};
use prybar_anim::check::Check;

#[test]
fn the_gun_leaves_the_picture() {
    // Down and out in the first half, and there it stays.
    let away = |k: f32| 20.0 * (2.0 * k).min(1.0);
    let all = found(&arms(), 0, |p, k| {
        (0..4).for_each(|i| p[i].position[2] -= away(k))
    });
    assert_eq!(all, [(Check::OutOfView, "gun".into())]);
}

#[test]
fn put_away_at_the_end_is_fine() {
    let all = found(&arms(), 0, |p, k| {
        (0..4).for_each(|i| p[i].position[2] -= 10.0 * k * k * k);
    });
    assert_eq!(all, []);
}
