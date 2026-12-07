use super::s;
use super::work::{extract, tree};
use crate::fixture::{json, prybar};

#[test]
fn list_and_extract_name_the_textures() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = tree(tmp.path());
    let mut cmd = prybar(tmp.path());
    cmd.args(["skin", "list", s(&mdl)]);
    let v = json(cmd, 0);
    let tex = &v["materials"][0]["textures"][0];
    assert_eq!(tex["path"], "materials/models/test/wood.vtf");
    assert_eq!(tex["vtf"]["format"], "DXT1");
    let (work, v) = extract(tmp.path(), &mdl);
    assert_eq!(v["files"][0]["vtf"], "materials/models/test/wood.vtf");
    assert!(work.join("skin.json").exists());
}

#[test]
fn status_sees_an_edited_png() {
    let tmp = tempfile::tempdir().unwrap();
    let (work, v) = extract(tmp.path(), &tree(tmp.path()));
    let mut cmd = prybar(tmp.path());
    cmd.args(["skin", "status", s(&work)]);
    assert_eq!(json(cmd, 0)["unchanged"], 1);
    super::work::paint(&v, |p| p[1] = 255);
    let mut cmd = prybar(tmp.path());
    cmd.args(["skin", "status", s(&work)]);
    assert_eq!(json(cmd, 0)["changed"].as_array().unwrap().len(), 1);
}
