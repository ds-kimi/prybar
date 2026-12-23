use prybar_mdl::ir::ModelIr;
use prybar_scene::pose;
use prybar_testkit::models::living;

use crate::moving::{anims::same_frames, merged, whole};

/// An export of `living` after `edit`, read over the untouched model.
fn edited(edit: impl Fn(&mut ModelIr)) -> (ModelIr, prybar_import::Import) {
    let mut ir = living();
    edit(&mut ir);
    let back = merged(&whole(&ir), &living());
    (ir, back)
}

/// Changed frames replace the old ones; events and fades stay. A blend
/// becomes one animation, which is said.
#[test]
fn changed_and_new_sequences() {
    let (ir, back) = edited(|ir| {
        ir.animations[0].frames[1][1].position[2] += 5.0;
        let mut new = ir.sequences[1].clone();
        new.name = "wave".into();
        ir.sequences.push(new);
    });
    let was = living().sequences;
    let names: Vec<_> = back.ir.sequences.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["swing", "delta", "post", "look", "wave"]);
    let (swing, look) = (&back.ir.sequences[0], &back.ir.sequences[3]);
    assert_eq!((&swing.events, swing.fade_in), (&was[0].events, 0.4));
    assert_eq!((look.anims.len(), look.group_size), (1, [1, 1]));
    for (i, name) in names.iter().enumerate() {
        let (a, b) = (pose::animation(&ir, i), pose::animation(&back.ir, i));
        same_frames(name, &a.unwrap().frames, &b.unwrap().frames);
    }
    let warned = &back.report.warnings;
    assert!(
        warned.len() == 1 && warned[0].contains("lost their blend"),
        "{warned:?}"
    );
}

/// A shape that changed is the file's; the others keep their pairs.
#[test]
fn a_changed_shape() {
    let (_, back) = edited(|ir| {
        ir.body_parts[0].models[0].meshes[0].flexes[1].deltas[0].position[2] = 9.0;
    });
    let flexes = &back.ir.body_parts[0].models[0].meshes[0].flexes;
    let mut found: Vec<_> = flexes.iter().map(|f| (f.desc, f.partner)).collect();
    found.sort_unstable();
    assert_eq!(found, [(1, 2), (3, 0)]);
    let frown = flexes.iter().find(|f| f.desc == 3).unwrap();
    assert_eq!(frown.deltas[0].position[2], 9.0);
    assert_eq!(back.ir.flex_controllers.len(), 2);
}

/// What hung from a deleted bone goes, with one warning.
#[test]
fn a_deleted_bone() {
    let mut like = living();
    let mut tail = like.bones[1].clone();
    tail.name = "tail".into();
    like.bones.push(tail);
    let mut hitbox = like.hitbox_sets[0].hitboxes[1].clone();
    hitbox.bone = 2;
    like.hitbox_sets[0].hitboxes.push(hitbox);
    let mut hook = like.attachments[0].clone();
    (hook.name, hook.bone) = ("hook".into(), 2);
    like.attachments.push(hook);
    let back = merged(&whole(&living()), &like);
    assert_eq!(back.ir.hitbox_sets[0].hitboxes.len(), 2);
    assert_eq!(back.ir.attachments.len(), 2);
    let warned = &back.report.warnings;
    assert!(
        warned.len() == 1 && warned[0].contains("(tail)"),
        "{warned:?}"
    );
}
