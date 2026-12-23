use crate::fixture::{json, model, prybar};
use std::path::Path;
use tempfile::tempdir;

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

#[test]
fn export_writes_a_glb_and_a_gltf_pair() {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("out");
    let mut cmd = prybar(tmp.path());
    cmd.args(["export", s(&mdl), "-o", s(&out)]);
    let r = json(cmd, 0);
    assert_eq!(r["models"].as_array().unwrap().len(), 1);
    let glb = std::fs::read(out.join("a/a.glb")).unwrap();
    assert_eq!(&glb[..4], b"glTF");
    let mut cmd = prybar(tmp.path());
    cmd.args([
        "export",
        s(&mdl),
        "-o",
        s(&out),
        "--format",
        "gltf",
        "--lods",
    ]);
    json(cmd, 0);
    // The fixture has no .phy, which only matters when asked for.
    assert!(!r["models"][0]["notes"].to_string().contains("collision"));
    let mut cmd = prybar(tmp.path());
    cmd.args(["export", s(&mdl), "-o", s(&out), "--physics"]);
    let notes = json(cmd, 0)["models"][0]["notes"].to_string();
    assert!(notes.contains("No collision model"), "{notes}");
    assert!(out.join("a/a.gltf").is_file() && out.join("a/a.bin").is_file());
}

#[test]
fn export_batch_partial_failure_and_bad_input() {
    let tmp = tempdir().unwrap();
    model(tmp.path(), "a");
    std::fs::write(tmp.path().join("models/bad.mdl"), b"IDST").unwrap();
    let out = tmp.path().join("out");
    let glob = tmp.path().join("models").join("*.mdl");
    let mut cmd = prybar(tmp.path());
    cmd.args(["export", s(&glob), "-o", s(&out)]);
    let r = json(cmd, 7);
    assert_eq!(r["models"].as_array().unwrap().len(), 1);
    assert_eq!(r["failures"][0]["code"], 4);
    let mut cmd = prybar(tmp.path());
    cmd.args(["export", s(&tmp.path().join("none.mdl")), "-o", s(&out)]);
    assert_eq!(json(cmd, 3)["failures"][0]["code"], 3);
}
