//! Things of one name or in one place, which real models have.

use prybar_mdl::ir::{AimAt, ProcBone};
use prybar_testkit::models::living;

use crate::moving::{hung, merged, whole};

/// Vortigaunt has two `cleaver_attachment`s, on different hands.
#[test]
fn two_attachments_of_one_name() {
    let mut ir = living();
    let mut second = ir.attachments[1].clone();
    second.name = "MUZZLE".into();
    ir.attachments.push(second);
    let aim = AimAt {
        parent: 0,
        aim: 2,
        ..AimAt::default()
    };
    ir.bones[1].procedural = Some(ProcBone::AimAtAttachment(aim));
    let back = merged(&whole(&ir), &ir);
    hung::same_attachments(&ir, &back.ir);
    assert_eq!(ir.bones[1].procedural, back.ir.bones[1].procedural);
    assert_eq!(back.report.warnings, [""; 0]);
}

/// Two lips meet in one place and part when the mouth moves.
#[test]
fn vertices_in_one_place_keep_their_own_moves() {
    let mut ir = living();
    let model = &mut ir.body_parts[0].models[0];
    model.vertices[3] = model.vertices[2].clone();
    let back = merged(&whole(&ir), &ir);
    assert_eq!(back.report.warnings, [""; 0]);
    let moved = |m: &prybar_mdl::ir::ModelIr| {
        let mesh = &m.body_parts[0].models[0].meshes[0];
        let one = |f: &prybar_mdl::ir::Flex| (f.desc, f.partner, f.deltas.len());
        mesh.flexes.iter().map(one).collect::<Vec<_>>()
    };
    assert_eq!(moved(&ir), moved(&back.ir));
}

/// Said when the model was made bigger, not when a scale only undoes the
/// size of the file.
#[test]
fn another_size_than_the_like_model() {
    let like = living();
    let import = |scale: f64| {
        let opts = prybar_import::Options {
            like: Some(std::sync::Arc::new(like.clone())),
            scale: Some(scale),
            ..Default::default()
        };
        let file = whole(&like).glb();
        prybar_import::import(&file, &mut prybar_import::NoFiles, &opts).unwrap()
    };
    let told = |scale| {
        let warned = import(scale).report.warnings;
        warned.iter().any(|w| w.contains("1.50 times the size"))
    };
    assert_eq!((told(1.0), told(1.5)), (false, true));
}
