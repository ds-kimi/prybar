//! Words of a QC that mean something else than they seem.

use prybar_import::Qc;
use prybar_testkit::models::living;

use super::odd::folder;
use crate::moving::{folder::over, whole};
use crate::support::read;

/// `$scale` counts from where it stands.
#[test]
fn each_file_has_its_own_scale() {
    let qc = "$body body body.smd\n$scale 2\n$sequence swing walk.smd\n";
    // The import itself keeps its size.
    let bones = read(&whole(&living())).unwrap().ir.bones;
    let text = |qc: &str, name: &str| {
        let (import, out) = over(&living(), "x.qc", &mut folder(&[("x.qc", qc)]));
        assert_eq!(import.ir.bones, bones);
        let file = out.into_iter().find(|f| f.0 == name).unwrap().1;
        String::from_utf8(file).unwrap()
    };
    let plain = "$body body body.smd\n$sequence swing walk.smd\n";
    assert_eq!(text(qc, "body.smd"), text(plain, "body.smd"));
    assert!(text(plain, "walk.smd").contains(" 12.000000"));
    assert!(!text(qc, "walk.smd").contains(" 12.000000"));
    assert!(text(qc, "walk.smd").contains(" 6.000000"));
}

/// Quoted values of options are no files, and frame 0 is no shape.
#[test]
fn values_and_the_base_frame() {
    let qc = "$model body body.smd { flexfile faces.vta { flex base frame 0 } }\n\
        $sequence swing \"walk\" loop fps 300 activity \"ACT_IDLE\" 1\n";
    let mut files = folder(&[("x.qc", qc)]);
    assert_eq!(
        Qc::read("x.qc", &mut files).unwrap().rates()["swing"],
        300.0
    );
    let (import, out) = over(&living(), "x.qc", &mut files);
    let mut names: Vec<&str> = out.iter().map(|f| f.0.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["body.smd", "faces.vta", "walk.smd", "x.qc"]);
    let warned = &import.report.warnings;
    assert!(warned.iter().all(|w| !w.contains("ACT_IDLE")), "{warned:?}");
}

/// A folder is checked like any path, and its `\` is a `/`.
#[test]
fn folders_stay_inside() {
    let qc = "$pushd \"..\\..\\up\"\n$body body q1.smd\n$popd\n\
        $pushd \"C:\\x\"\n$body body q2.smd\n$popd\n$pushd \"sub\\dir\"\n$body body q3.smd\n";
    let (_, out) = over(&living(), "x.qc", &mut folder(&[("x.qc", qc)]));
    let names: Vec<&str> = out.iter().map(|f| f.0.as_str()).collect();
    assert_eq!(names, ["x.qc", "sub/dir/q3.smd"]);
}
