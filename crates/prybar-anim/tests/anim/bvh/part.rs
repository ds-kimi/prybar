use glam::DVec3;

use super::known::soma;
use super::people::{number, person};
use super::write::Frame;
use super::{put, turn, way};
use crate::limb::body::path;

/// The left hand turns over, 90 degrees in 3 seconds, at 120 frames a second.
pub fn turns() -> String {
    let one = |i: i32| -> Frame {
        let roll = turn(DVec3::X, f64::from(i) / 4.0);
        (DVec3::Y * 93.0, vec![("LeftHand", roll)])
    };
    soma().write(120.0, &(0..=360).map(one).collect::<Vec<_>>())
}

#[test]
fn a_part_of_a_file_at_another_speed() {
    let ir = person(true);
    let length = |more: &str, rest: &str| {
        let b = put(&ir, &turns(), more, rest).unwrap();
        (b.seconds(), b.fps)
    };
    assert_eq!(length("", ""), (3.0, 30.0));
    assert_eq!(length(", \"from\": 1, \"till\": 2.5", ""), (1.5, 30.0));
    assert_eq!(length(", \"speed\": 2", ", \"fps\": 60"), (1.5, 60.0));
    assert_eq!(length(", \"fit\": true", ", \"seconds\": 1"), (1.0, 30.0));
    let late = put(&ir, &turns(), ", \"till\": 4", "").unwrap_err();
    assert!(
        late.contains("base.till") && late.contains("3.000 s"),
        "{late}"
    );
}

/// The bone in the middle of the forearm takes half, though it hangs on the
/// upper arm.
#[test]
fn a_twist_bone_shares_the_turn_of_the_hand() {
    let ir = person(true);
    let b = put(&ir, &turns(), "", "").unwrap();
    let gone = |name: &str| {
        let all = path(&ir, &b, number(&ir, name));
        all[0].1.angle_between(all[90].1).to_degrees()
    };
    assert!((gone("L Hand") - 90.0).abs() < 0.1, "{}", gone("L Hand"));
    assert!(
        (gone("L ForeTwist") - 45.0).abs() < 2.0,
        "{}",
        gone("L ForeTwist")
    );
    assert!(gone("L Forearm") < 0.1);
    let (a, hand) = (way(&ir, &b, "L Forearm")[0], way(&ir, &b, "L Hand")[0]);
    assert!(way(&ir, &b, "L ForeTwist")[90].distance(a.lerp(hand, 0.5)) < 0.05);
}

/// Everything else of a spec works on top.
#[test]
fn keys_and_reaches_go_on_top() {
    let ir = person(true);
    let more = ", \"reach\": [{\"bone\": \"ValveBiped.Bip01_R_Hand\", \"to\": \"model\", \
                \"at\": [-10, -15, 50], \"from\": 1}]";
    let b = put(&ir, &turns(), "", more).unwrap();
    let hand = way(&ir, &b, "R Hand");
    assert!(hand[60].distance(glam::Vec3::new(-10.0, -15.0, 50.0)) < 0.05);
}
