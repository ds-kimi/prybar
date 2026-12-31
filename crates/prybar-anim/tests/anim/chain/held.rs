use super::rope::{frames, made, rope};
use crate::limb::body::{self, LEFT, RIGHT};

/// Hand over hand: the bones held are in the hands as long as they are, and
/// nothing jumps when one lets go and takes the next.
#[test]
fn hands_change_their_grip() {
    let (ir, first) = rope(24);
    let ask = "\"seconds\": 2, \"fps\": 60, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope23\", \"pins\": [\
        {\"bone\": \"rope0\"}, \
        {\"bone\": \"rope12\", \"to\": \"L Hand\", \"at\": [1, 0, 0], \"till\": 1}, \
        {\"bone\": \"rope16\", \"to\": \"L Hand\", \"from\": 1.2}]}], \"keys\": [\
        {\"t\": 1, \"bone\": \"L UpperArm\", \"turn\": {\"axis\": \"z\", \"deg\": 20}}, \
        {\"t\": 2, \"bone\": \"L UpperArm\", \"turn\": {\"axis\": \"z\", \"deg\": -10}}]";
    let b = made(&ir, ask);
    let all = frames(&ir, &b, first);
    let hand = body::path(&ir, &b, LEFT[2]);
    let on = |f: usize, i: usize| hand[f].1.inverse() * (all[f][i].0 - hand[f].0);
    for f in 0..60 {
        assert!(
            on(f, 12).distance(glam::Vec3::X) < 0.01,
            "{f}: {}",
            on(f, 12)
        );
    }
    for f in 73..121 {
        assert!(on(f, 16).distance(on(72, 16)) < 0.01);
    }
    for w in all.windows(2) {
        assert!(w[0].iter().zip(&w[1]).all(|(a, b)| a.0.distance(b.0) < 4.0));
    }
}

/// The other way round: a hand reaches for a bone of the rope and goes
/// where it swings. Both at once are a circle.
#[test]
fn a_hand_goes_along_with_a_rope() {
    let (ir, first) = rope(8);
    let reach = "\"reach\": [{\"bone\": \"R Hand\", \"to\": \"rope5\", \"at\": [0, 0, 0]}]";
    let rope = |pin: &str| {
        format!(
            "\"seconds\": 1, {reach}, \"chain\": [{{\"from\": \"rope0\", \"to\": \"rope7\", \
             \"pins\": [{{\"bone\": \"rope0\"}}{pin}]}}], \"keys\": [{{\"t\": 0.3, \"bone\": \
             \"rope0\", \"move\": [-4, 0, 0], \"in\": \"model\"}}]"
        )
    };
    let b = made(&ir, &rope(""));
    let (all, hand) = (frames(&ir, &b, first), body::path(&ir, &b, RIGHT[2]));
    assert!(b.warnings.is_empty(), "{:?}", b.warnings);
    assert!(hand
        .iter()
        .zip(&all)
        .all(|(h, r)| h.0.distance(r[5].0) < 0.01));
    let both = body::made(&ir, &rope(", {\"bone\": \"rope6\", \"to\": \"R Hand\"}"));
    assert!(both.unwrap_err().contains("depends on"));
}

/// A pin that takes a bone on its way takes it along: it does not stay
/// behind for the time of its `blend`.
#[test]
fn a_moving_bone_is_taken_along() {
    let (ir, first) = rope(8);
    let ask = "\"seconds\": 1, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope7\", \"gravity\": 0, \
               \"pins\": [{\"bone\": \"rope0\"}, {\"bone\": \"rope4\", \"from\": 0.5, \"blend\": 0.2}]}], \
               \"keys\": [{\"t\": 1, \"bone\": \"rope0\", \"in\": \"model\", \"ease\": \"linear\", \
               \"move\": [-40, 0, 0]}]";
    let b = made(&ir, ask);
    assert!(b.warnings.is_empty(), "{:?}", b.warnings);
    let all = frames(&ir, &b, first);
    for w in all[15..].windows(2) {
        let went = w[0][4].0.x - w[1][4].0.x;
        assert!((went - 40.0 / 30.0).abs() < 0.05, "{went}");
    }
}

#[test]
fn pins_too_far_apart_are_told() {
    let (ir, _) = rope(5);
    let ask = "\"seconds\": 1, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope4\", \"pins\": [\
               {\"bone\": \"rope0\"}, {\"bone\": \"rope4\", \"to\": \"model\", \"at\": [11, -12, 10]}]}]";
    let b = made(&ir, ask);
    assert!(
        b.warnings[0].contains("3.00 units too far apart"),
        "{:?}",
        b.warnings
    );
}

/// Held in its middle both sides hang down, and the hand goes back and
/// forth: no bone folds back on the one before, so none flips over.
#[test]
fn held_in_the_middle_nothing_flips() {
    let (ir, first) = rope(31);
    let b = made(
        &ir,
        "\"seconds\": 2, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope30\", \
         \"pins\": [{\"bone\": \"rope15\", \"to\": \"gun\"}]}], \"keys\": [\
         {\"t\": 0.5, \"bone\": \"gun\", \"move\": [8, 0, 0]}, \
         {\"t\": 1, \"bone\": \"gun\", \"move\": [-8, 3, 0]}, \
         {\"t\": 1.5, \"bone\": \"gun\", \"move\": [6, -3, 0]}]",
    );
    let all = frames(&ir, &b, first);
    for (f, w) in all.windows(2).enumerate() {
        for (i, (a, b)) in w[0].iter().zip(&w[1]).enumerate() {
            let turned = a.1.angle_between(b.1).to_degrees();
            assert!(turned < 60.0, "frame {f}, bone {i}: {turned}");
        }
    }
}
