use glam::Vec3;
use prybar_anim::bones::pieces;
use prybar_anim::{bake, deliver, Spec};
use prybar_mdl::ir::{Attachment, Hitbox, HitboxSet};

use super::things::{cupboard, DOOR, KNOB};
use super::{same, shown, with};

const LEAF: &str = r#"[{"name": "door", "take": [{"pieces": [2]}, {"material": "brass"}],
    "edge": ["-x", "y"], "attachments": ["knob"]}]"#;

#[test]
fn pieces_are_found_and_numbered() {
    let (all, count) = pieces(&cupboard(), 2);
    assert_eq!((all.len(), count), (2, 3));
    assert_eq!((all[1].id, all[1].triangles), (2, 12));
    assert_eq!(all[1].min, DOOR[0].map(f64::from));
    assert_eq!(all[1].max, DOOR[1].map(f64::from));
    assert_eq!(all[1].materials, ["wood"]);
}

/// Nothing moves until an animation says so, then only the leaf, around
/// its edge.
#[test]
fn a_door_opens_around_its_hinge() {
    let old = cupboard();
    let mut ir = old.clone();
    ir.attachments = vec![Attachment {
        name: "knob".into(),
        local: old.bones[0].pose_to_bone,
        ..Attachment::default()
    }];
    let made = with(&mut ir, LEAF).unwrap();
    assert_eq!(
        (made.added[0].at, made.added[0].vertices),
        ([-20.0, -1.0, 30.0], 72)
    );
    assert_eq!(made.added[0].parent, "root");
    assert!(made.warnings.len() == 1 && made.warnings[0].contains("$staticprop"));
    assert_eq!((ir.flags, ir.sequences[0].bone_weights.len()), (0, 2));
    same(&old, &ir);
    let spec = br#"{"v": 1, "name": "open", "seconds": 1,
        "keys": [{"t": 1, "bone": "door", "turn": {"axis": "z", "deg": -90}}]}"#;
    let spec = Spec::parse(spec).unwrap();
    let baked = bake(&ir, &spec).unwrap();
    let (before, after) = (shown(&old, &[]), shown(&ir, baked.frames.last().unwrap()));
    for (i, (a, b)) in before.iter().zip(&after).enumerate() {
        let d = *a - Vec3::new(-20.0, -1.0, 0.0);
        let turned = Vec3::new(-20.0 + d.y, -1.0 - d.x, a.z);
        let want = if i < 36 { *a } else { turned };
        assert!(b.distance(want) < 1e-3, "{i}: {b} {want}");
    }
    deliver((&mut ir, None), &spec, &baked).unwrap();
    // The attachment was in the origin of the model.
    let at = ir.attachments[0].local.map(|r| r[3]);
    assert_eq!(ir.attachments[0].bone, 1);
    assert!(Vec3::from(at).distance(Vec3::new(20.0, 1.0, -30.0)) < 1e-3);
}

#[test]
fn a_box_that_cuts_is_told_and_boxes_go_along() {
    let mut ir = cupboard();
    ir.hitbox_sets = vec![HitboxSet {
        hitboxes: vec![Hitbox {
            group: 3,
            ..Hitbox::default()
        }],
        ..HitboxSet::default()
    }];
    let cut = r#"[{"name": "top", "take": [{"box": [[-99, -99, 50], [99, 99, 99]]}]},
        {"name": "knob", "parent": "top", "pivot": [15, -4, 29], "take": [{"material": "BRASS"}]}]"#;
    let made = with(&mut ir, cut).unwrap();
    let torn = |w: &String| w.contains("bones[0] (top)") && w.contains("stretch");
    assert!(made.warnings.iter().any(torn), "{:?}", made.warnings);
    assert_eq!(made.added[1].parent, "top");
    let knob = &ir.hitbox_sets[0].hitboxes[2];
    assert_eq!((knob.bone, knob.min[0]), (2, KNOB[0][0] - 15.0));
    assert_eq!(knob.group, 3);
    same(&cupboard(), &ir);
}
