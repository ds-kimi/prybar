use crate::model::bone;
use prybar_anim::rig::{describe, Limb};
use prybar_mdl::ir::ModelIr;

/// A hand along x with its thumb at +y.
fn hand(side: &str, fingers: usize) -> Limb {
    let name = |n: &str| format!("{side} {n}");
    let mut ir = ModelIr {
        bones: vec![
            bone(&name("UpperArm"), -1, [0.0; 3], [0.0; 3]),
            bone(&name("Forearm"), 0, [10.0, 0.0, 0.0], [0.0; 3]),
            bone(&name("Hand"), 1, [9.0, 0.0, 0.0], [0.0; 3]),
            bone(&name("Finger0"), 2, [1.0, 1.0, 0.0], [0.0; 3]),
        ],
        ..ModelIr::default()
    };
    for i in 1..=fingers {
        let at = [4.0, 2.0 - i as f32, 0.0];
        ir.bones
            .push(bone(&name(&format!("Finger{i}")), 2, at, [0.0; 3]));
    }
    describe(&ir, None).limbs.remove(0)
}

/// Fingers ahead, the thumb of a left hand on the left: the palm is up. For
/// a right hand it is down.
#[test]
fn the_rig_tells_where_fingers_and_palm_are() {
    for (side, up) in [("L", 1.0), ("R", -1.0)] {
        let told = hand(side, 3).palm.expect("a hand with fingers");
        assert!(told.fingers[0] > 0.999, "{told:?}");
        assert!(told.palm[2] * up > 0.999, "{told:?}");
    }
    assert!(hand("L", 1).palm.is_none());
}
