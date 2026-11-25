use crate::fixture::{json, model, prybar};
use std::path::Path;
use tempfile::tempdir;

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn bundle_writes_a_folder_and_exits_7_when_files_are_missing() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("out");
    let mut cmd = prybar(tmp.path());
    cmd.args(["bundle", s(&mdl), "-o", s(&out)]);
    let r = json(cmd, 7);
    assert!(out.join("models/a.mdl").is_file());
    assert!(!r["missing"].as_array().unwrap().is_empty());
    let mut cmd = prybar(tmp.path());
    cmd.args(["bundle", s(&mdl), "-o", s(&out)]);
    json(cmd, 2);
    let mut cmd = prybar(tmp.path());
    cmd.args([
        "bundle",
        s(&mdl),
        "-o",
        s(&out),
        "--overwrite",
        "--allow-missing",
    ]);
    json(cmd, 0);
}

#[test]
fn bundle_packs_a_vpk() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("a_dir.vpk");
    let mut cmd = prybar(tmp.path());
    cmd.args(["bundle", s(&mdl), "-o", s(&out), "--allow-missing"]);
    let r = json(cmd, 0);
    assert_eq!(r["format"], "vpk");
    assert!(out.is_file());
}
