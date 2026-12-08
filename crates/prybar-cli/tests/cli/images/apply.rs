use super::s;
use super::work::{extract, paint, tree, variant};
use crate::fixture::{json, prybar};

#[test]
fn apply_replace_then_deps_lists_the_override() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = tree(tmp.path());
    let (work, v) = extract(tmp.path(), &mdl);
    paint(&v, |p| p[1] = 255);
    let out = tmp.path().join("built");
    let mut cmd = prybar(tmp.path());
    cmd.args(["skin", "apply", s(&work), "-o", s(&out)]);
    let v = json(cmd, 0);
    assert_eq!(v["built"][0]["path"], "materials/models/test/wood.vtf");
    let mut cmd = prybar(tmp.path());
    cmd.args(["deps", s(&mdl), "--with", s(&out)]);
    let d = json(cmd, 0);
    let files = d["files"].as_array().unwrap();
    let wood = files
        .iter()
        .find(|f| f["path"].as_str().unwrap().ends_with("wood.vtf"));
    assert_eq!(wood.unwrap()["origin"], "override");
    let (bundled, vtf) = (tmp.path().join("bundle"), "materials/models/test/wood.vtf");
    let mut cmd = prybar(tmp.path());
    cmd.args(["bundle", s(&mdl), "--with", s(&out), "-o", s(&bundled)]);
    json(cmd, 0);
    let read = |d: &std::path::Path| std::fs::read(d.join(vtf)).unwrap();
    assert_eq!(read(&bundled), read(&out), "the built texture ships");
}

#[test]
fn apply_variant_prints_qc_and_bad_suffix_is_usage() {
    let tmp = tempfile::tempdir().unwrap();
    let (work, v) = extract(tmp.path(), &tree(tmp.path()));
    paint(&v, |p| p[0] = 0);
    let out = tmp.path().join("built");
    let r = json(variant(tmp.path(), &work, &out, "dark"), 0);
    assert!(r["qc"].as_str().unwrap().contains("box_dark"));
    json(variant(tmp.path(), &work, &out, "BAD!"), 2);
}

#[test]
fn status_of_a_missing_work_folder_is_not_found() {
    let tmp = tempfile::tempdir().unwrap();
    let mut cmd = prybar(tmp.path());
    cmd.args(["skin", "status", s(&tmp.path().join("none"))]);
    json(cmd, 3);
}
