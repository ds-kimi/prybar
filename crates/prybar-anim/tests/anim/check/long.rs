//! What is fine for a moment and wrong when it goes on.

use super::{add, bones, found};
use glam::Quat;
use prybar_anim::check::Check;
use prybar_mdl::ir::{ModelIr, Pose};

/// An arm along x and a loose wheel. The wrist turns to both sides in one
/// sequence and bends in another.
fn arm() -> ModelIr {
    let mut ir = ModelIr {
        bones: bones(&[
            ("Bip01 L UpperArm", -1, [0.0, 0.0, 0.0]),
            ("Bip01 L Forearm", 0, [10.0, 0.0, 0.0]),
            ("Bip01 L Hand", 1, [10.0, 0.0, 0.0]),
            ("Bip01 L Finger0", 2, [1.0, 1.0, 0.0]),
            ("Bip01 L Finger1", 2, [4.0, 1.0, 0.0]),
            ("Bip01 L Finger2", 2, [4.0, -1.0, 0.0]),
            ("wheel", -1, [0.0, 20.0, 60.0]),
        ]),
        ..ModelIr::default()
    };
    add(&mut ir, "twist", |p, k| wring(p, (k - 0.5) * 60.0, 0.0));
    add(&mut ir, "bend", |p, k| wring(p, 0.0, 50.0 * k));
    add(&mut ir, "still", |_, _| ());
    ir
}

fn wring(p: &mut [Pose], twist: f32, bend: f32) {
    let bend = Quat::from_rotation_y(bend.to_radians());
    p[2].quat = (bend * Quat::from_rotation_x(twist.to_radians())).to_array();
}

#[test]
fn a_wrist_twisted_and_bent() {
    let held = |k: f32, long: f32| f32::from(u8::from(k > 0.1 && k < 0.1 + long));
    let far = |long: f32| found(&arm(), 0, |p, k| wring(p, 80.0 * held(k, long), 50.0));
    let wrung = (Check::BentWrist, "Bip01 L Hand".to_owned());
    assert!(far(0.6).contains(&wrung), "{:?}", far(0.6));
    // On its way through, or one of the two alone.
    assert!(!far(0.2).contains(&wrung));
    let bent = found(&arm(), 0, |p, _| wring(p, 0.0, 60.0));
    assert!(!bent.contains(&wrung), "{bent:?}");
    // The model itself is held so.
    let mut ir = arm();
    add(&mut ir, "idle", |p, _| wring(p, 80.0, 50.0));
    let like = found(&ir, 0, |p, k| wring(p, 80.0 * held(k, 0.6), 50.0));
    assert!(!like.contains(&wrung), "{like:?}");
}

#[test]
fn a_turn_at_one_speed() {
    let turn = |flags: i32, fall: f32, way: fn(f32) -> f32| {
        let all = found(&arm(), flags, |p, k| {
            p[6].quat = Quat::from_rotation_x(way(k) * std::f32::consts::TAU).to_array();
            p[6].position[2] -= fall * k * k;
        });
        all.contains(&(Check::EvenSpeed, "wheel".into()))
    };
    assert!(turn(0, 0.0, |k| k));
    // Eased, a wheel that runs in a loop, and one that was thrown.
    assert!(!turn(0, 0.0, |k| k * k * (3.0 - 2.0 * k)));
    assert!(!turn(1, 0.0, |k| k));
    assert!(!turn(0, 300.0, |k| k));
    // One stretch that may be does not hide one that may not.
    let thrown = found(&arm(), 0, |p, k| {
        let (fall, spin) = ((k - 0.5).min(0.0) + 0.5, (k - 0.5).max(0.0));
        p[6].quat = Quat::from_rotation_x(20.0 * fall + 16.0 * spin).to_array();
        p[6].position[2] -= 300.0 * fall * fall;
    });
    let told = thrown.iter().filter(|f| f.0 == Check::EvenSpeed);
    assert_eq!(told.count(), 1, "{thrown:?}");
}
