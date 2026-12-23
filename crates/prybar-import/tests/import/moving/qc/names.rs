use prybar_testkit::models::living;

use super::odd::folder;
use crate::moving::folder::over;
use crate::support::rig;

/// A dot in a mesh's name is no file ending, and a mark at the start of a
/// QC no word.
#[test]
fn dots_and_marks() {
    let mut ir = rig();
    ir.body_parts[0].models.truncate(1);
    ir.body_parts[0].name = "x".into();
    ir.body_parts[0].models[0].name = "arms.v2".into();
    let qc = "\u{feff}$pushd src\n$body arms arms.v2.smd\n$body legs legs.v2.smd\n";
    let (_, out) = over(&ir, "x.qc", &mut folder(&[("x.qc", qc)]));
    let names: Vec<&str> = out.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(names, ["x.qc", "src/arms.v2.smd"]);
}

/// A pair drawn as one shape, as authors do.
#[test]
fn a_pair_drawn_whole() {
    let mut ir = living();
    ir.flex_descs[3] = "grin".into();
    let qc = "$model body body.smd { flexfile f.vta { flexpair grin 1 frame 1 } }\n";
    let (import, out) = over(&ir, "x.qc", &mut folder(&[("x.qc", qc)]));
    let vta = out.iter().find(|f| f.0 == "f.vta").unwrap();
    let text = String::from_utf8_lossy(&vta.1);
    let shape = text.rsplit("time 1").next().unwrap();
    assert!(shape.lines().count() > 2, "{text}");
    let warned = &import.report.warnings;
    assert!(warned.iter().all(|w| !w.contains("grin")), "{warned:?}");
}
