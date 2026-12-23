use prybar_testkit::models::rig;

use super::odd::folder;
use crate::moving::folder::{over, Folder};

/// A choice the QC has another file for is not taken by its place.
#[test]
fn a_choice_keeps_its_own_file() {
    let mut ir = rig();
    let part = &mut ir.body_parts[0];
    part.name = "hat".into();
    part.models.truncate(1);
    part.models.push(part.models[0].clone());
    part.models[0].name = "hat_b".into();
    part.models[1].name = "hat_c".into();
    let qc = "$bodygroup hat { studio \"hat_a.smd\" studio \"hat_b.smd\" }";
    let mut files = folder(&[("x.qc", qc), ("hat_a.smd", "kept")]);
    let (_, out) = over(&ir, "x.qc", &mut files);
    let text = |n: &str| &out.iter().find(|f| f.0 == n).unwrap().1;
    assert_eq!(text("hat_a.smd"), b"kept");
    assert!(text("hat_b.smd").len() > 100);
}

/// Ten includes of itself would be read ten times each, and so on.
#[test]
fn a_file_that_includes_itself_ends() {
    let text = "$include x.qc\n".repeat(10);
    let mut files: Folder = folder(&[("x.qc", &text)]);
    let (import, out) = over(&rig(), "x.qc", &mut files);
    assert_eq!(out.len(), 1);
    let many = |w: &String| w.contains("too many files");
    assert!(import.report.warnings.iter().any(many));
}
