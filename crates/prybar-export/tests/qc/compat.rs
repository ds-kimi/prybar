use prybar_export::qc::{qc_files, Names, QcOptions};
use prybar_mdl::ir::IncludeModel;

/// Crowbar issue #16: escape-aware studiomdl builds misread `\`.
#[test]
fn game_paths_use_forward_slashes() {
    let mut ir = super::fixture::ir();
    ir.name = r"props\crate.mdl".into();
    ir.material_dirs = vec![r"models\props\".into()];
    ir.include_models = vec![IncludeModel {
        path: r"models\anims\shared.mdl".into(),
        ..IncludeModel::default()
    }];
    let text = qc_files(&ir, &Names::new(&ir), QcOptions::default())
        .remove(0)
        .text;
    assert!(text.contains("$modelname \"props/crate.mdl\""));
    assert!(text.contains("$cdmaterials \"models/props/\""));
    // studiomdl adds `models/` itself.
    assert!(text.contains("$includemodel \"anims/shared.mdl\""));
    assert!(!text.contains('\\'), "{text}");
}

/// Crowbar PR #18: ragdolls with concave bones need `$concaveperjoint`.
#[test]
fn ragdoll_with_concave_bone_gets_per_joint_flag() {
    let text = {
        let ir = super::fixture::ir();
        qc_files(&ir, &Names::new(&ir), QcOptions::default())
            .remove(0)
            .text
    };
    assert!(text.contains("$concaveperjoint"));
}

#[test]
fn bloodlines_phoneme_filter_round_trips_to_qc() {
    let mut ir = super::fixture::ir();
    let qc = |ir: &prybar_mdl::ModelIr| qc_files(ir, &Names::new(ir), QcOptions::default());
    assert!(!qc(&ir)[0].text.contains("$phonemefilter"));
    ir.phoneme_filter = [0.1, 0.3];
    assert!(qc(&ir)[0].text.contains("$phonemefilter 0.1 0.3\n"));
}

/// VTMB fork compilers read `$vtmbbonerotation`; stock studiomdl would
/// reject it, so it is kept as a comment and only for 2531.
#[test]
fn bloodlines_rotation_flag_is_a_qc_comment() {
    let mut ir = super::fixture::ir();
    ir.bones[0].flags |= 0x02;
    let qc = |ir: &prybar_mdl::ModelIr| qc_files(ir, &Names::new(ir), QcOptions::default());
    assert!(!qc(&ir)[0].text.contains("vtmbbonerotation"));
    ir.version = 2531;
    let name = ir.bones[0].name.clone();
    let line = format!("// $vtmbbonerotation \"{name}\" \"model\"\n");
    assert!(qc(&ir)[0].text.contains(&line));
}
