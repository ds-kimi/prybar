//! What the hand holds.

use super::arms::{arms, swing, CAP, GUN, HAND, MAG};
use super::found;
use prybar_anim::check::Check;

#[test]
fn quiet_when_all_goes_along() {
    let all = found(&arms(), 0, |p, k| {
        [GUN, MAG, CAP, HAND]
            .iter()
            .for_each(|&i| p[i].position[0] += 2.0 * swing(k));
    });
    assert_eq!(all, []);
}

#[test]
fn a_part_stays_in_the_air() {
    let all = found(&arms(), 0, |p, k| {
        [GUN, MAG, HAND]
            .iter()
            .for_each(|&i| p[i].position[0] += 2.0 * swing(k));
    });
    assert_eq!(all, [(Check::LeftBehind, "cap".into())]);
}

#[test]
fn the_hand_slips() {
    let all = found(&arms(), 0, |p, k| {
        [GUN, MAG, CAP]
            .iter()
            .for_each(|&i| p[i].position[0] += 2.0 * swing(k));
    });
    assert_eq!(all, [(Check::LostGrip, "Bip01 R Hand".into())]);
}
