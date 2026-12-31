use glam::DVec3;

use crate::bvh::known::soma;
use crate::bvh::people::{person, stands};
use crate::bvh::write::Frame;
use crate::bvh::{put, turn, way};

fn all(count: i32, one: impl Fn(f64) -> Frame) -> String {
    let frames: Vec<Frame> = (0..count).map(|i| one(f64::from(i) / 30.0)).collect();
    soma().write(30.0, &frames)
}

/// Straight behind there is no shortest way around: it must be upright.
#[test]
fn a_file_that_faces_backward_stays_on_its_feet() {
    let ir = person(true);
    let back = all(3, |_| {
        (DVec3::Y * 93.0, vec![("Hips", turn(DVec3::Y, 180.0))])
    });
    let b = put(&ir, &back, "", "").unwrap();
    for bone in ["Head1", "L Foot", "R UpperArm"] {
        assert!(
            way(&ir, &b, bone)[0].distance(stands(bone)) < 12.0,
            "{bone}"
        );
    }
}

/// Both knees bend by 90 degrees in the second half, the feet stretched out
/// behind: ankles lower than those of who stands.
#[test]
fn who_kneels_later_stands_on_the_ground_before() {
    let kneels = |t: f64| match t < 1.0 {
        true => (DVec3::Y * 93.0, Vec::new()),
        false => {
            let back = turn(DVec3::X, 90.0);
            let turns = ["LeftShin", "RightShin", "LeftFoot", "RightFoot"];
            (DVec3::Y * 41.5, turns.map(|j| (j, back)).to_vec())
        }
    };
    let ir = person(true);
    let b = put(&ir, &all(60, kneels), "", "").unwrap();
    let foot = way(&ir, &b, "L Foot");
    assert!((foot[5].z - stands("L Foot").z).abs() < 0.1, "{}", foot[5]);
    assert!(foot[50].z < foot[5].z - 0.5, "{}", foot[50]);
}

/// Goes on for a metre without a step, so the feet go too.
#[test]
fn a_glide_is_no_stand() {
    let ir = person(true);
    let glides = all(150, |t| (DVec3::new(0.0, 93.0, 20.0 * t), Vec::new()));
    let b = put(&ir, &glides, "", "").unwrap();
    let [foot, hips] = ["L Foot", "Pelvis"].map(|n| way(&ir, &b, n));
    for f in [0, 75, 149] {
        assert!((foot[f] - hips[f]).distance(foot[0] - hips[0]) < 0.1, "{f}");
    }
}
