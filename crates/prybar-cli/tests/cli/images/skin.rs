use super::work::{extract, tree};
use super::{png, s};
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

/// Replace takes another picture, revert puts the extract back; a file
/// that is not listed is not found (exit 3).
#[test]
fn replace_and_revert_one_work_file() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = tree(tmp.path());
    let (work, x) = extract(tmp.path(), &mdl);
    let file = x["files"][0]["file"].as_str().unwrap();
    let rel = std::path::Path::new(file).strip_prefix(&work).unwrap();
    let rel = rel.to_string_lossy().replace('\\', "/");
    let pic = tmp.path().join("pic.png");
    png(&pic, [9, 9, 9], 8);
    let mut cmd = prybar(tmp.path());
    cmd.args(["skin", "replace", s(&work), &rel, s(&pic)]);
    assert_eq!(json(cmd, 0)["width"], 8);
    let mut cmd = prybar(tmp.path());
    cmd.args(["skin", "revert", s(&work), &rel]);
    assert_eq!(json(cmd, 0)["original"], true);
    let mut cmd = prybar(tmp.path());
    cmd.args(["skin", "revert", s(&work), "skin0/nope.png"]);
    json(cmd, 3);
}
