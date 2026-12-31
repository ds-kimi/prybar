use glam::{DVec3, Vec3};

use super::known::{along, soma, soma77};
use super::people::{number, person, stands};
use super::write::{Frame, Skeleton};
use super::{direction, put, turn, way};
use crate::limb::body::path;
use crate::model::rest;

/// Stands, then lifts the right arm sideways and the forearm up.
fn waves(root: f64) -> Vec<Frame> {
    let arm = |k: f64| {
        let up = turn(DVec3::Z, 80.0 - 100.0 * k);
        let bent = turn(DVec3::Z, 80.0 - 160.0 * k);
        let down = turn(DVec3::Z, -80.0);
        let turns = vec![("RightArm", up), ("RightForeArm", bent), ("LeftArm", down)];
        (DVec3::Y * root, turns)
    };
    (0..=10).map(|i| arm(f64::from(i) / 10.0)).collect()
}

/// The right hand is the right one, goes where the file has it, and nobody
/// leaves the ground.
#[test]
fn a_wave_from_a_smaller_body_looks_the_same() {
    for valve in [true, false] {
        let ir = person(valve);
        let b = put(&ir, &soma().write(20.0, &waves(93.0)), "", "").unwrap();
        assert_eq!((b.fps, b.frames.len()), (20.0, 11));
        // The file has the arm 10 degrees over level, then 80 of the forearm.
        let upper = direction(&ir, &b, 10, ["R UpperArm", "R Forearm"]);
        let lower = direction(&ir, &b, 10, ["R Forearm", "R Hand"]);
        let deg = |d: f32| (d.to_radians().cos(), d.to_radians().sin());
        assert!(
            upper.distance(Vec3::new(-deg(20.0).0, 0.0, deg(20.0).1)) < 0.02,
            "{upper}"
        );
        assert!(
            lower.distance(Vec3::new(-deg(80.0).0, 0.0, deg(80.0).1)) < 0.02,
            "{lower}"
        );
        let (hand, head) = (way(&ir, &b, "R Hand"), way(&ir, &b, "Head1"));
        assert!(hand[0].z < 40.0 && hand[10].z > head[10].z);
        for foot in ["L Foot", "R Foot"] {
            let (at, own) = (way(&ir, &b, foot), stands(foot));
            assert!(at.iter().all(|p| p.distance(at[0]) < 1e-3));
            assert!((at[0].z - own.z).abs() < 0.2, "{foot} {}", at[0]);
        }
    }
}

/// With nothing but the arms turned the rest is as in the bind pose, however
/// the skeleton of the file is built.
#[test]
fn who_stands_in_the_file_stands() {
    let ir = person(true);
    let files: [(&str, Skeleton); 4] = [
        ("30", soma()),
        ("77", soma77()),
        ("30 along", along(soma())),
        ("77 along", along(soma77())),
    ];
    for (what, s) in files {
        let b = put(&ir, &s.write(30.0, &waves(93.0)), "", "").unwrap();
        for bone in ["Pelvis", "Spine4", "Head1", "L Foot", "R Toe0"] {
            let i = number(&ir, bone);
            let (at, now) = path(&ir, &b, i)[0];
            let bind = prybar_scene::pose::compose(
                &ir.bones,
                &ir.bones.iter().map(rest).collect::<Vec<_>>(),
            )[i];
            let off = now.angle_between(bind.to_scale_rotation_translation().1);
            assert!(off.to_degrees() < 4.0, "{what} {bone} {}", off.to_degrees());
            assert!(at.distance(stands(bone)) < 2.5, "{what} {bone} {at}");
        }
        let lower = direction(&ir, &b, 10, ["R Forearm", "R Hand"]);
        assert!(lower.z > 0.95, "{what} {lower}");
    }
}
