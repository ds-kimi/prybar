mod edges;
mod edits;
mod holds;
mod ik;
mod included;
mod level;
mod order;
mod spelled;
mod twins;

use prybar_mdl::ir::{Eyeball, ModelIr};
use prybar_scene::pose;
use prybar_testkit::models::living;

use super::{anims::same_frames, hung, merged, whole};
use crate::support::strip_extras;

/// Everything but the meshes, which are the file's.
fn restored(ir: &ModelIr, back: &ModelIr) {
    let names = |m: &ModelIr| -> Vec<_> { m.sequences.iter().map(|s| s.name.clone()).collect() };
    assert_eq!(names(ir), names(back));
    assert_eq!(ir.sequences, back.sequences);
    assert_eq!(ir.animations.len(), back.animations.len());
    for (a, b) in ir.animations.iter().zip(&back.animations) {
        assert_eq!((a.fps, a.flags), (b.fps, b.flags));
        same_frames(&a.name, &a.frames, &b.frames);
    }
    hung::same_attachments(ir, back);
    assert_eq!(ir.hitbox_sets, back.hitbox_sets);
    assert_eq!(ir.pose_params, back.pose_params);
    assert_eq!(
        (&ir.surface_prop, &ir.key_values),
        (&back.surface_prop, &back.key_values)
    );
    assert_eq!(ir.bones[1].surface_prop, back.bones[1].surface_prop);
    assert_eq!((&ir.ik_chains, ir.mass), (&back.ik_chains, back.mass));
    assert_eq!(ir.flex_descs, back.flex_descs);
    assert_eq!(ir.flex_controllers, back.flex_controllers);
    assert_eq!(ir.flex_rules, back.flex_rules);
}

/// An untouched export gets back all that glTF dropped, with the
/// properties an export writes or without any.
#[test]
fn an_untouched_export_is_whole_again() {
    let ir = living();
    let mut file = whole(&ir);
    for lost in [0, 1] {
        let back = merged(&file, &ir);
        // Without them only the general warning about that remains.
        assert_eq!(back.report.warnings.len(), lost, "{:?}", back.report);
        restored(&ir, &back.ir);
        let flexes = |m: &ModelIr| m.body_parts[0].models[0].meshes[0].flexes.clone();
        let (a, b) = (flexes(&ir), flexes(&back.ir));
        assert_eq!(a.len(), b.len());
        assert_eq!((a[0].partner, a[0].targets), (b[0].partner, b[0].targets));
        assert_eq!(hung::hulls(&ir), hung::hulls(&back.ir));
        assert_eq!(
            ir.physics.as_ref().unwrap().blocks,
            back.ir.physics.unwrap().blocks
        );
        strip_extras(&mut file);
    }
}

/// A plain export holds neither layers nor blends nor collision.
#[test]
fn what_the_file_lacks_is_kept() {
    let ir = living();
    let mut file = prybar_gltf::export(&ir, &Default::default());
    file.json.as_object_mut().unwrap().remove("animations");
    let back = merged(&file.into(), &ir);
    restored(&ir, &back.ir);
    assert_eq!(ir.physics, back.ir.physics);
    assert!(back
        .report
        .notes
        .iter()
        .any(|n| n.starts_with("4 sequences")));
}

/// Eyes hang from the file's bones and wear its materials.
#[test]
fn eyes_are_restored() {
    let mut ir = living();
    ir.flex_descs.push("lid".into());
    let model = &mut ir.body_parts[0].models[0];
    model.eyeballs = vec![Eyeball {
        name: "eye".into(),
        bone: 1,
        texture: 1,
        upper_lid_flex_desc: 4,
        lower_lid_flex_desc: 3,
        ..Eyeball::default()
    }];
    let back = merged(&whole(&ir), &ir);
    assert_eq!(
        back.ir.body_parts[0].models[0].eyeballs,
        ir.body_parts[0].models[0].eyeballs
    );
    assert_eq!(back.report.warnings, [""; 0]);
    assert!(pose::animation(&back.ir, 0).is_some());
}
