//! Keys that put bones of a chain somewhere.

use glam::Vec3;

use super::rope::{frames, made, rope};
use crate::limb::body::path;

/// Keys that carry a grip and stay where they ended, and the rope let go
/// there: they move one bone of it and leave the bones beside it as long as
/// they are, each still along its own length.
#[test]
fn neighbors_keep_their_length() {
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

/// It starts from its own pose with one bone put aside, without gravity:
/// bringing it back to its lengths is no speed.
#[test]
fn a_start_beside_its_place_does_not_whip() {
    let (ir, first) = rope(16);
    let b = made(
        &ir,
        "\"seconds\": 0.5, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope15\", \"start\": \"base\", \
         \"gravity\": 0}], \"keys\": [{\"t\": 0, \"bone\": \"rope8\", \"move\": [0, 0, 6], \"in\": \"model\"}]",
    );
    let all = frames(&ir, &b, first);
    for (i, (a, b)) in all[0].iter().zip(&all[1]).enumerate() {
        let off = a.0.distance(b.0);
        assert!(off < 0.2, "bone {i}: {off}");
    }
}

/// A row from the tip to the root, stiff: what turns its first bone, on which
/// no other of the row hangs, stays; so does the last when it is put aside.
#[test]
fn turns_stay_whichever_way_the_row_goes() {
    let (ir, first) = rope(5);
    let ask = |bones: &str, key: &str| {
        let ask = format!(
            "\"seconds\": 0.2, \"chain\": [{{\"bones\": [{bones}], \"stiffness\": 1}}], \
             \"keys\": [{{\"t\": 0, \"bone\": \"rope4\", {key}}}]"
        );
        path(&ir, &made(&ir, &ask), first + 4)[0].1 * Vec3::X
    };
    let up = "\"rope4\", \"rope3\", \"rope2\", \"rope1\", \"rope0\"";
    let turned = ask(up, "\"turn\": {\"axis\": \"z\", \"deg\": 60}");
    assert!((turned.y - 0.866).abs() < 0.01, "{turned}");
    let down = "\"rope0\", \"rope1\", \"rope2\", \"rope3\", \"rope4\"";
    let aside = ask(down, "\"move\": [0, 1, 0]");
    assert!(aside.x > 0.8, "{aside}");
}
