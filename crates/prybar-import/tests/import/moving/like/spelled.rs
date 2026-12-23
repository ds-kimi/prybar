use prybar_mdl::ir::ModelIr;
use prybar_testkit::models::flexed;

use crate::moving::{folder::over, merged, qc::odd::folder, whole};

/// Two shapes, whose names a rule would spell the same.
fn twins() -> ModelIr {
    let mut ir = flexed();
    ir.body_parts[0].models.truncate(1);
    ir.body_parts[0].base = 1;
    ir.flex_descs = ["base", "Blink.L", "Blink_L"].map(String::from).into();
    let mesh = &mut ir.body_parts[0].models[0].meshes[0];
    let mut second = mesh.flexes[0].clone();
    (second.desc, second.deltas[0].position) = (2, [0.0, 7.0, 0.0]);
    mesh.flexes.push(second);
    ir
}

#[test]
fn twins_of_a_model_stay_apart() {
    let back = merged(&whole(&twins()), &twins()).ir;
    assert_eq!(back.flex_descs, twins().flex_descs);
}

/// In a QC too, and one an import wrote is found by its new spelling.
#[test]
fn twins_of_a_qc_stay_apart() {
    for names in [["Blink.L", "Blink_L"], ["Blink_L", "Blink-L"]] {
        let qc = format!(
            "$model body body.smd {{ flexfile f.vta {{ flex {} frame 1\n flex {} frame 2 }} }}\n",
            names[0], names[1]
        );
        let (import, out) = over(&twins(), "x.qc", &mut folder(&[("x.qc", &qc)]));
        let warned = &import.report.warnings;
        assert!(
            warned.iter().all(|w| !w.contains("no shape key")),
            "{warned:?}"
        );
        let vta = out.iter().find(|f| f.0 == "f.vta").unwrap();
        let text = String::from_utf8_lossy(&vta.1);
        let second = text.rsplit("time 2").next().unwrap();
        assert!(second.lines().count() > 2, "{text}");
    }
}
