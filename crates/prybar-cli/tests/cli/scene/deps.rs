use crate::fixture::{json, model, prybar};
use std::path::Path;
use tempfile::tempdir;

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn deps_lists_companions_and_missing_materials() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let mut cmd = prybar(tmp.path());
    cmd.args(["deps", s(&mdl)]);
    let r = json(cmd, 0);
    let files = r["files"].as_array().unwrap();
    let origin = |p: &str| {
        files
            .iter()
            .find(|f| f["path"].as_str().unwrap().ends_with(p))
            .map(|f| f["origin"].as_str().unwrap().to_owned())
    };
    assert_eq!(origin("a.mdl").as_deref(), Some("loose"));
    assert_eq!(origin("a.vvd").as_deref(), Some("loose"));
    assert!(!r["missing"].as_array().unwrap().is_empty());
}

#[test]
fn deps_refuses_unknown_games_and_missing_models() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let mut cmd = prybar(tmp.path());
    cmd.args(["deps", s(&mdl), "-g", "nope"]);
    json(cmd, 2);
    let mut cmd = prybar(tmp.path());
    cmd.args(["deps", s(&tmp.path().join("none.mdl"))]);
    json(cmd, 3);
}
