use prybar_anim::rig::{describe, Role, Side};

use super::model::model;

#[test]
fn names_give_roles_and_limbs() {
    let mut ir = model();
    ir.bones[2].name = "ValveBiped.Bip01_L_UpperArm".into();
    let rig = describe(&ir, None);
    let hand = &rig.bones[4];
    assert_eq!((hand.role, hand.side), (Some(Role::Hand), Some(Side::Left)));
    assert_eq!(rig.limbs[0].name, "left_hand");
    assert_eq!(rig.limbs[0].reach, 19.0);
    assert_eq!(rig.sequences[1].seconds, 0.5);
}

/// In `idle` and at the start of `work` the mag is in the gun, later it
/// slides down its own axis or so.
#[test]
fn loose_parts_and_hinges_are_found() {
    let rig = describe(&model(), None);
    assert!(
        rig.follow.iter().all(|f| f.share[0] < 1.0),
        "{:?}",
        rig.follow
    );
    let find = |name: &str| rig.moves.iter().find(|m| m.bone == name).unwrap();
    let elbow = find("L Forearm").turn.clone().unwrap();
    assert_eq!(elbow.sequence, "work");
    assert!((elbow.axis[2].abs() - 1.0).abs() < 1e-3, "{elbow:?}");
    assert!((elbow.to - elbow.from - 0.6f64.to_degrees()).abs() < 0.1);
    let slide = find("mag").slide.clone().unwrap();
    assert!((slide.to - slide.from - 2.0).abs() < 0.01, "{slide:?}");
}

/// Bones named by number: three jointed fingers make a hand.
#[test]
fn a_hand_is_found_by_its_shape() {
    let mut ir = model();
    for i in 0..6 {
        let mut b = ir.bones[4].clone();
        b.position = [2.0, 0.0, 0.0];
        b.parent = if i % 2 == 0 { 4 } else { 4 + i };
        ir.bones.push(b);
    }
    for (i, b) in ir.bones.iter_mut().enumerate() {
        b.name = format!("n{i:03}");
    }
    let rig = describe(&ir, None);
    assert_eq!(rig.bones[4].role, Some(Role::Hand));
    assert_eq!(rig.bones[2].role, Some(Role::UpperArm));
    assert!(rig.bones[4].guessed && !rig.bones[0].guessed);
}

/// Without fingers no bone is a hand, a chest with a neck and two arms
/// least of all; parts of words are no body parts.
#[test]
fn what_only_looks_like_a_body_is_none() {
    let mut ir = model();
    let far = |parent, y| prybar_mdl::ir::Bone {
        parent,
        position: [0.0, y, 0.0],
        ..ir.bones[4].clone()
    };
    let more: Vec<_> = [4, 5, 4, 7, 4, 9].map(|p| far(p, 12.0)).into();
    ir.bones.extend(more);
    for (i, b) in ir.bones.iter_mut().enumerate() {
        b.name = format!("n{i:03}");
    }
    (ir.bones[0].name, ir.bones[1].name) = ("flash_indicator".into(), "slide_to_eject".into());
    let rig = describe(&ir, None);
    assert!(
        rig.bones.iter().all(|b| b.role.is_none()),
        "{:?}",
        rig.bones
    );
}
