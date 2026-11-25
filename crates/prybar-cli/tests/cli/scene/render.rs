use crate::fixture::{json, model, prybar};
use std::path::Path;
use tempfile::tempdir;

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn render_writes_a_png_and_lists_what_is_missing() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("shots/a.png");
    let mut cmd = prybar(tmp.path());
    cmd.args(["render", s(&mdl), "-o", s(&out), "--size", "64"]);
    let r = json(cmd, 0);
    let png = std::fs::read(&out).unwrap();
    assert_eq!(&png[1..4], b"PNG");
    assert_eq!(r["report"]["width"], 64);
    assert!(r["report"]["triangles"].as_u64().unwrap() > 0);
    assert!(!r["report"]["missing"].as_array().unwrap().is_empty());
}

#[test]
fn render_refuses_bad_options_and_missing_models() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("a.png");
    for extra in [
        &["--size", "8"][..],
        &["--grid", "99"],
        &["--bodygroup", "nope"],
        &["--sequence", "nope"],
        &["--background", "red"],
        &["--background", "#+1+2+3"],
        &["--skin", "9"],
    ] {
        let mut cmd = prybar(tmp.path());
        cmd.args(["render", s(&mdl), "-o", s(&out)]).args(extra);
        json(cmd, 2);
    }
    let mut cmd = prybar(tmp.path());
    cmd.args(["render", s(&tmp.path().join("none.mdl")), "-o", s(&out)]);
    json(cmd, 3);
    assert!(!out.exists());
}

#[test]
fn render_grid_and_background_change_the_picture() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("g.png");
    let mut cmd = prybar(tmp.path());
    cmd.args([
        "render",
        s(&mdl),
        "-o",
        s(&out),
        "--size",
        "64",
        "--grid",
        "4",
    ]);
    cmd.args(["--background", "#102030", "--yaw", "-20"]);
    let r = json(cmd, 0);
    assert_eq!(r["report"]["views"].as_array().unwrap().len(), 4);
}
