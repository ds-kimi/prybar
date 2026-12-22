// limits: allow fns -- one helper the other files share
use prybar_gltf::{export, Options, Units};
use prybar_import::Origin;
use prybar_mdl::ir::ModelIr;

use super::support::{prop, read, rig, same, File};

pub fn exported(ir: &ModelIr, units: Units) -> File {
    let opts = Options {
        lods: true,
        units,
        ..Options::default()
    };
    export(ir, &opts).into()
}

#[test]
fn rig_with_body_groups_and_lods_comes_back() {
    for units in [Units::Meters, Units::Source] {
        let ir = rig();
        let back = read(&exported(&ir, units)).unwrap();
        same(&ir, &back.ir);
        assert_eq!(back.origin, Origin::Recorded);
        assert_eq!(back.report.warnings, [""; 0]);
        assert_eq!(back.report.fixes, [""; 0]);
        assert_eq!(back.ir.name, "test/rig.mdl");
        assert_eq!(back.ir.surface_prop, "flesh");
        assert_eq!(back.ir.material_dirs, ir.material_dirs);
        assert_eq!(back.ir.flags, 0);
        assert!(
            back.ir.body_parts[0].models[1].lods.is_empty(),
            "blank stays blank"
        );
    }
}

#[test]
fn static_prop_comes_back() {
    let ir = prop();
    let back = read(&exported(&ir, Units::Meters)).unwrap();
    same(&ir, &back.ir);
    assert_eq!(back.ir.flags, 0x10);
}

/// A model without bones carries the conversion on each mesh node.
#[test]
fn boneless_model_becomes_a_static_prop() {
    let mut ir = prop();
    ir.bones.clear();
    ir.flags = 0;
    let back = read(&exported(&ir, Units::Meters)).unwrap();
    same(&prop(), &back.ir);
    assert_eq!(back.origin, Origin::Recorded);
    assert_eq!(back.ir.flags, 0x10);
}

/// Overrides move the recorded points with the mesh, and a rigged export
/// in Source units is known by its armature once the record is gone.
#[test]
fn overrides_and_lost_units() {
    let mut ir = rig();
    ir.eye_position = [0.0, 0.0, 64.0];
    ir.illum_position = [1.0, 2.0, 3.0];
    let mut file = exported(&ir, Units::Source);
    let twice = prybar_import::Options {
        scale: Some(2.0),
        ..Default::default()
    };
    let files = &mut prybar_import::NoFiles;
    let back = prybar_import::import(&file.glb(), files, &twice)
        .unwrap()
        .ir;
    let near = |a: [f32; 3], b: [f32; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3);
    assert!(near(back.eye_position, [0.0, 0.0, 128.0]));
    assert!(near(back.illum_position, [2.0, 4.0, 6.0]));
    super::support::strip_extras(&mut file);
    let back = read(&file).unwrap();
    assert_eq!(back.origin, Origin::Named);
    assert!((back.ir.bones[1].position[2] - 10.0).abs() < 1e-3);
}
