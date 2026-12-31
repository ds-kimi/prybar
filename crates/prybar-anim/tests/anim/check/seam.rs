use super::{arms::arms, found};
use prybar_anim::check::Check;

#[test]
fn one_frame_away_from_the_others() {
    let all = found(&arms(), 0, |p, k| {
        let far = if k > 0.5 { 5.0 } else { 0.0 };
        (0..4).for_each(|i| p[i].position[0] += far);
    });
    let jumps = all.iter().filter(|f| f.0 == Check::Jump);
    // The gun and the hand; the parts go with the gun.
    assert_eq!(jumps.count(), 2, "{all:?}");
}

#[test]
fn a_loop_does_not_close() {
    let all = found(&arms(), 1, |p, k| {
        (0..4).for_each(|i| p[i].position[0] += 2.0 * k)
    });
    assert_eq!(all.len(), 2, "{all:?}");
    assert!(all.iter().all(|f| f.0 == Check::LoopGap));
    // The same is fine for one that plays once.
    let once = found(&arms(), 0, |p, k| {
        (0..4).for_each(|i| p[i].position[0] += 2.0 * k)
    });
    assert_eq!(once, []);
}
