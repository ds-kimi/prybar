use glam::{EulerRot, Quat, Vec3};

use super::rope::{frames, made, rope};
use crate::limb::body::path;

/// A grip just before a frame is as good as one on it.
#[test]
fn a_grip_just_before_a_frame_does_not_kick() {
    let (ir, first) = rope(16);
    let at = |from: &str| {
        let ask = format!(
            "\"seconds\": 1, \"chain\": [{{\"from\": \"rope0\", \"to\": \"rope15\", \"pins\": [\
             {{\"bone\": \"rope0\"}}, {{\"bone\": \"rope9\", \"to\": \"gun\", \"from\": {from}}}]}}], \
             \"keys\": [{{\"t\": 0.3, \"bone\": \"rope0\", \"move\": [6, 0, 0]}}]"
        );
        frames(&ir, &made(&ir, &ask), first)
    };
    let (on, before) = (at("0.33333333"), at("0.3333"));
    for (f, (a, b)) in on.iter().zip(&before).enumerate() {
        for (i, (a, b)) in a.iter().zip(b).enumerate() {
            let off = a.0.distance(b.0);
            assert!(off < 0.5, "frame {f}, bone {i}: {off}");
        }
    }
}

/// Made pointing up it hangs opposite to its own pose, where any side is as
/// short a turn: it sways in circles without spinning.
#[test]
fn made_upward_it_does_not_spin() {
    let (mut ir, first) = rope(12);
    let up = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2);
    let (z, y, x) = up.to_euler(EulerRot::ZYX);
    ir.bones[first].quat = up.to_array();
    ir.bones[first].rotation = [x, y, z];
    let b = made(
        &ir,
        "\"seconds\": 2, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope11\"}], \"keys\": [\
         {\"t\": 0.4, \"bone\": \"rope0\", \"move\": [2, 0, 0]}, \
         {\"t\": 0.8, \"bone\": \"rope0\", \"move\": [0, 2, 0]}, \
         {\"t\": 1.2, \"bone\": \"rope0\", \"move\": [-2, 0, 0]}, \
         {\"t\": 1.6, \"bone\": \"rope0\", \"move\": [0, -2, 0]}]",
    );
    let all = frames(&ir, &b, first);
    assert!(all[0][11].0.z < -11.0, "{}", all[0][11].0);
    for (f, w) in all.windows(2).enumerate() {
        let turned = w[0][5].1.angle_between(w[1][5].1).to_degrees();
        assert!(turned < 15.0, "frame {f}: {turned}");
    }
}

/// Two bones in a row cannot come closer: both stay on their pins, told.
#[test]
fn pins_too_close_are_told() {
    let (ir, first) = rope(8);
    let b = made(
        &ir,
        "\"seconds\": 0.5, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope7\", \"pins\": [\
         {\"bone\": \"rope3\", \"to\": \"model\", \"at\": [0, -12, 20]}, \
         {\"bone\": \"rope4\", \"to\": \"model\", \"at\": [1, -12, 20]}]}]",
    );
    assert!(b.warnings[0].contains("1.00 units too far apart, or too close"));
    let end = path(&ir, &b, first + 4)[9].0;
    assert!(end.distance(Vec3::new(1.0, -12.0, 20.0)) < 0.01, "{end}");
}

/// Keys that carry a grip and stay where they ended, and the rope let go
/// there: they move one bone of it and leave the bones beside it as long as
/// they are, each still along its own length.
#[test]
fn keys_that_place_a_bone_do_not_stretch_its_neighbors() {
    let (ir, first) = rope(16);
    let b = made(
        &ir,
        "\"seconds\": 1.5, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope15\", \"pins\": [\
         {\"bone\": \"rope0\"}, {\"bone\": \"rope8\", \"till\": 0.7}]}], \"keys\": [\
         {\"t\": 0, \"bone\": \"rope8\", \"at\": [8, -12, 14], \"in\": \"model\"}, \
         {\"t\": 0.6, \"bone\": \"rope8\", \"at\": [3, -12, 16], \"in\": \"model\"}]",
    );
    for (f, row) in frames(&ir, &b, first).iter().enumerate() {
        for (i, w) in row.windows(2).enumerate() {
            let off = (w[0].1 * Vec3::X).angle_between(w[1].0 - w[0].0);
            assert!(off < 0.02, "frame {f}, bone {i}: {off}");
        }
    }
}
