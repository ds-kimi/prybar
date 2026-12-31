use glam::{DVec3, Vec3};

use crate::bvh::known::soma;
use crate::bvh::people::person;
use crate::bvh::write::Frame;
use crate::bvh::{put, turn, way};

/// Steps on the spot while the whole body goes along at 40 cm a second,
/// turned to the side of the file.
fn walks() -> Vec<Frame> {
    let one = |i: i32| {
        let t = f64::from(i) / 30.0;
        let lift = |phase: f64| 40.0 * (std::f64::consts::TAU * t + phase).sin().max(0.0);
        let side = turn(DVec3::Y, 90.0);
        let (l, r) = (lift(0.0), lift(std::f64::consts::PI));
        let turns = vec![
            ("Hips", side),
            ("LeftLeg", side * turn(DVec3::X, -l)),
            ("LeftShin", side * turn(DVec3::X, l)),
            ("LeftFoot", side),
            ("RightLeg", side * turn(DVec3::X, -r)),
            ("RightShin", side * turn(DVec3::X, r)),
            ("RightFoot", side),
        ];
        (DVec3::new(40.0 * t, 93.0, 0.0), turns)
    };
    (0..=60).map(one).collect()
}

/// It starts to the front of the model, whichever way it went in the file.
#[test]
fn the_way_is_told_and_can_be_taken_off() {
    let (ir, text) = (person(true), soma().write(30.0, &walks()));
    let b = put(&ir, &text, "", "").unwrap();
    let source = b.source.as_ref().unwrap();
    // Legs of 34 units, not 85 centimetres.
    assert!(
        (source.travel - 80.0 * 0.4).abs() < 1.0,
        "{}",
        source.travel
    );
    assert!((source.speed - source.travel / 2.0).abs() < 0.02);
    let hips = way(&ir, &b, "Pelvis");
    let gone = hips[60] - hips[0];
    assert!(gone.normalize().distance(Vec3::NEG_Y) < 0.02, "{gone}");
    let b = put(&ir, &text, ", \"in_place\": true", "").unwrap();
    let hips = way(&ir, &b, "Pelvis");
    assert!(hips.iter().all(|p| p.distance(hips[0]) < 1.0));
    let foot = way(&ir, &b, "L Foot");
    let high = foot.iter().map(|p| p.z).fold(f32::MIN, f32::max);
    assert!(high > foot[0].z + 3.0, "{high}");
}

/// An entity that goes along needs the speed it is played at.
#[test]
fn the_speed_is_that_of_the_animation() {
    let (ir, text) = (person(true), soma().write(30.0, &walks()));
    let speed = |more: &str, rest: &str| put(&ir, &text, more, rest).unwrap().source.unwrap().speed;
    let own = speed("", "");
    for (more, rest) in [
        (", \"speed\": 2", ""),
        (", \"fit\": true", ", \"seconds\": 1"),
    ] {
        assert!((speed(more, rest) - 2.0 * own).abs() < 0.1);
    }
}

/// Models that make motion let feet drift a little.
#[test]
fn a_foot_that_drifts_is_held() {
    let shake = |i: i32| {
        let t = f64::from(i);
        let lean = turn(DVec3::X, 0.5 * (t * 0.3).sin());
        let at = DVec3::new((t * 0.2).sin(), 93.0 + 0.5 * (t * 0.7).cos(), t * 0.05);
        (at, vec![("LeftLeg", lean), ("RightLeg", lean)])
    };
    let frames: Vec<Frame> = (0..60).map(shake).collect();
    let ir = person(true);
    let b = put(&ir, &soma().write(30.0, &frames), "", "").unwrap();
    for foot in ["L Foot", "R Foot"] {
        let at = way(&ir, &b, foot);
        assert!(at.iter().all(|p| p.distance(at[0]) < 1e-2), "{foot} {at:?}");
    }
    let hips = way(&ir, &b, "Pelvis");
    assert!(hips.iter().any(|p| p.distance(hips[0]) > 0.3));
}
