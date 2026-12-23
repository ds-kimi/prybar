use prybar_mdl::ir::ModelIr;
use prybar_testkit::models::{flexed, living};

use super::{merged, whole};
use crate::support::read;

/// `living` as a `$staticprop` of one bone, its first animation still.
fn still() -> ModelIr {
    let mut ir = living();
    ir.flags |= 0x10;
    ir.bones.truncate(1);
    ir.attachments.clear();
    ir.hitbox_sets.clear();
    let models = ir.body_parts.iter_mut().flat_map(|p| &mut p.models);
    for v in models.flat_map(|m| &mut m.vertices) {
        v.weights = vec![(0, 1.0)];
    }
    for frame in ir.animations.iter_mut().flat_map(|a| &mut a.frames) {
        frame.truncate(1);
    }
    ir
}

/// studiomdl would compile a static prop to one still frame.
#[test]
fn an_animated_prop_is_not_static() {
    let mut ir = still();
    assert_eq!(read(&whole(&ir)).unwrap().ir.flags & 0x10, 0x10);
    // The same turn with every sign changed is no movement.
    let turned = &mut ir.animations[0].frames[1][0].quat;
    *turned = turned.map(|c| -c);
    assert_eq!(read(&whole(&ir)).unwrap().ir.flags & 0x10, 0x10);
    let frames = &mut ir.animations[0].frames;
    // Little enough per frame that no two neighbours differ.
    let slid = |f: usize| {
        let mut pose = frames[0].clone();
        pose[0].position[2] += f as f32 * 9e-4;
        pose
    };
    *frames = (0..400).map(slid).collect();
    ir.animations[0].frame_count = 400;
    let back = read(&whole(&ir)).unwrap();
    assert_eq!(back.ir.flags & 0x10, 0);
    assert!(back.report.notes.iter().any(|n| n.contains("$staticprop")));
}

/// Blender tells `A` from `a`, Source does not.
#[test]
fn shapes_that_differ_in_case() {
    let mut ir = flexed();
    ir.body_parts[0].base = 1;
    ir.body_parts[0].models.truncate(1);
    let mesh = &mut ir.body_parts[0].models[0].meshes[0];
    let mut second = mesh.flexes[0].clone();
    second.desc = 2;
    mesh.flexes.push(second);
    (ir.flex_descs[1], ir.flex_descs[2]) = ("A".into(), "a".into());
    let back = read(&whole(&ir)).unwrap();
    assert!(back.report.warnings.iter().any(|w| w.contains("a -> a_2")));
    assert_eq!(back.ir.body_parts[0].models[0].meshes[0].flexes.len(), 2);
}

/// A box far smaller than the mesh stays a box when the mesh shrinks.
#[test]
fn a_box_never_turns_inside_out() {
    let mut like = living();
    (like.hull_min, like.hull_max) = ([-1.0; 3], [1.0; 3]);
    let mut ir = like.clone();
    for v in &mut ir.body_parts[0].models[0].vertices {
        v.position = v.position.map(|c| c * 0.1);
    }
    let back = merged(&whole(&ir), &like).ir;
    assert_eq!((back.hull_min, back.hull_max), ([-1.0; 3], [1.0; 3]));
}
