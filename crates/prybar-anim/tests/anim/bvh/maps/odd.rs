use glam::DVec3;

use super::still;
use crate::bvh::known::soma;
use crate::bvh::part::turns;
use crate::bvh::people::{number, person};
use crate::bvh::put;
use crate::limb::body::path;

/// One joint of a back named by hand leaves the bones around it moving.
#[test]
fn a_named_joint_leaves_the_others() {
    let map = ", \"map\": {\"Spine2\": \"Bip01 Spine2\"}";
    let b = put(&person(false), &still(&soma()), map, "").unwrap();
    let source = b.source.unwrap();
    assert_eq!(source.bones["Bip01 Spine2"], "Spine2");
    assert_eq!(source.bones["Bip01 Spine1"], "Spine1 + Spine2");
}

#[test]
fn a_roll_joint_is_no_forearm() {
    let mut s = soma();
    // Between the forearm, 12, and the hand.
    for j in &mut s.joints {
        j.1 = j.1.map(|p| if p > 12 { p + 1 } else { p });
    }
    s.joints[13].1 = Some(13);
    s.joints[13].2 = DVec3::X * 14.0;
    let roll = ("LeftForeArmRoll".into(), Some(12), DVec3::X * 13.0);
    s.joints.insert(13, roll);
    s.rest.push(glam::DQuat::IDENTITY);
    let b = put(&person(false), &still(&s), "", "").unwrap();
    let source = b.source.unwrap();
    assert_eq!(source.bones["Bip01 L Forearm"], "LeftForeArm");
    assert_eq!(source.bones["Bip01 L UpperArm"], "LeftArm");
    assert!(source.unused.contains(&"LeftForeArmRoll".into()));
}

/// It gets no share of the hand then, and this joint does not turn.
#[test]
fn a_joint_can_move_a_twist_bone_itself() {
    let ir = person(true);
    let map = ", \"map\": {\"LeftHandThumbEnd\": null, \"Jaw\": \"ValveBiped.Bip01_L_ForeTwist\"}";
    let b = put(&ir, &turns(), map, "").unwrap();
    let all = path(&ir, &b, number(&ir, "L ForeTwist"));
    assert!(all[0].1.angle_between(all[90].1).to_degrees() < 0.1);
}
