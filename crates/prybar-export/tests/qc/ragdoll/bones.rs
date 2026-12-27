use prybar_export::qc::{qc_files, Names, QcOptions};
use prybar_mdl::ir::ProcBone;
use prybar_mdl::ModelIr;

fn qc(ir: &ModelIr) -> String {
    let files = qc_files(ir, &Names::new(ir), QcOptions::default());
    files[0].text.clone()
}

/// The gibs of HL2 are grates, so nothing gets stuck on them.
#[test]
fn contents_other_than_solid_are_written() {
    let mut ir = super::super::fixture::ir();
    let mut with = |contents| {
        ir.bones.iter_mut().for_each(|b| b.contents = contents);
        qc(&ir)
    };
    assert!(with(0x8).contains("$contents \"grate\"\n"));
    assert!(with(0x0200_0008).contains("$contents \"grate\" \"monster\"\n"));
    for none in [0, 1, 0x18] {
        assert!(!with(none).contains("$contents"));
    }
}

/// studiomdl reads the bounce of a rigid jiggle bone too.
#[test]
fn a_rigid_jiggle_bone_keeps_its_bounce() {
    let mut ir = super::super::fixture::ir();
    let Some(ProcBone::Jiggle(j)) = &mut ir.bones[2].procedural else {
        panic!("the tail jiggles");
    };
    j.flags = 0x02 | 0x04 | 0x08;
    (j.params[12], j.params[16]) = (0.7, 0.6);
    let text = qc(&ir);
    assert!(text.contains("    yaw_bounce 0.7\n"), "{text}");
    assert!(text.contains("    pitch_bounce 0.6\n"), "{text}");
}

/// A track of 41 pieces would come back as one hull that fills its curve.
#[test]
fn many_pieces_are_allowed_for() {
    let mut ir = super::super::fixture::ir();
    let solid = &mut ir.physics.as_mut().unwrap().solids[1];
    let piece = solid.pieces[0].clone();
    solid.pieces = vec![piece.clone(); 40];
    assert!(!qc(&ir).contains("$maxconvexpieces"));
    let solid = &mut ir.physics.as_mut().unwrap().solids[1];
    solid.pieces.push(piece);
    assert!(qc(&ir).contains("  $maxconvexpieces 41\n"));
}
