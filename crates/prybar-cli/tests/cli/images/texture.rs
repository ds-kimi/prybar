use super::{png, s};
use crate::fixture::{json, prybar};

#[test]
fn image_to_vtf_reports_format_mips_and_info() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, vtf) = (tmp.path().join("a.png"), tmp.path().join("a.vtf"));
    png(&src, [200, 30, 30], 8);
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&src), "-o", s(&vtf), "--format", "dxt1"]);
    cmd.args(["--no-mips", "--flag", "no_lod"]);
    let v = json(cmd, 0);
    assert_eq!(
        (v["format"].as_str(), v["mips"].as_u64()),
        (Some("DXT1"), Some(1))
    );
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&vtf), "--info"]);
    let v = json(cmd, 0);
    assert_eq!(v["width"], 8);
    assert!(v["flag_names"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f == "no_lod"));
}

#[test]
fn like_copies_the_template_and_decode_reads_it_back() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, vtf) = (tmp.path().join("a.png"), tmp.path().join("a.vtf"));
    png(&src, [10, 20, 30], 8);
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&src), "-o", s(&vtf), "--format", "dxt5"]);
    json(cmd, 0);
    let (like, back) = (tmp.path().join("l.vtf"), tmp.path().join("b.png"));
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&src), "-o", s(&like), "--like", s(&vtf)]);
    assert_eq!(json(cmd, 0)["format"], "DXT5");
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&like), "-o", s(&back)]);
    assert_eq!(json(cmd, 0)["width"], 8);
}

#[test]
fn png_output_never_lands_on_another_kind_of_file() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, vtf) = (tmp.path().join("a.png"), tmp.path().join("a.vtf"));
    png(&src, [10, 20, 30], 8);
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&src), "-o", s(&vtf)]);
    json(cmd, 0);
    let tga = tmp.path().join("a.tga");
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&vtf), "-o", s(&tga)]);
    json(cmd, 2);
    assert!(!tga.exists());
    let mdl = crate::fixture::model(tmp.path(), "a");
    let before = std::fs::read(&mdl).unwrap();
    let mut cmd = prybar(tmp.path());
    cmd.args(["render", s(&mdl), "-o", s(&mdl), "--size", "16"]);
    json(cmd, 2);
    assert_eq!(std::fs::read(&mdl).unwrap(), before);
}

/// Not the texture, which is only missing because the model is.
#[test]
fn a_missing_model_is_named() {
    let tmp = tempfile::tempdir().unwrap();
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", "gone.mdl", "--material", "a", "-o", "a.png"]);
    let error = json(cmd, 3)["error"]["message"].to_string();
    assert!(error.contains("gone.mdl"), "{error}");
}
