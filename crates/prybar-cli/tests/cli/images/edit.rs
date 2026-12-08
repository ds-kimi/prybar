use super::{png, s};
use crate::fixture::{json, prybar};
use crate::vtf_support;

#[test]
fn bad_sizes_and_resize_pot() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, vtf) = (tmp.path().join("a.png"), tmp.path().join("a.vtf"));
    png(&src, [1, 2, 3], 6);
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&src), "-o", s(&vtf)]);
    json(cmd, 4);
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&src), "-o", s(&vtf), "--resize", "pot"]);
    assert_eq!(json(cmd, 0)["width"], 8);
}

#[test]
fn overwrite_flag_names_and_missing_input_are_usage_or_not_found() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, vtf) = (tmp.path().join("a.png"), tmp.path().join("a.vtf"));
    png(&src, [1, 2, 3], 8);
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&src), "-o", s(&vtf)]);
    json(cmd, 0);
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&src), "-o", s(&vtf)]);
    json(cmd, 2);
    let mut cmd = prybar(tmp.path());
    cmd.args([
        "texture",
        s(&src),
        "-o",
        s(&vtf),
        "--overwrite",
        "--flag",
        "nope",
    ]);
    json(cmd, 2);
    let none = tmp.path().join("none.png");
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&none), "-o", s(&vtf), "--overwrite"]);
    json(cmd, 5);
}

#[test]
fn vtf_to_vtf_changes_flags_only() {
    let tmp = tempfile::tempdir().unwrap();
    let (a, b) = (tmp.path().join("a.vtf"), tmp.path().join("b.vtf"));
    let bytes = vtf_support::vtf(5, 13, (4, 4), 1, &vtf_support::dxt1_red_blue());
    std::fs::write(&a, &bytes).unwrap();
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&a), "-o", s(&b), "--flag", "clamp_s"]);
    assert_ne!(json(cmd, 0)["before"], json_after(&b));
    let (old, new) = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
    assert_eq!((old.len(), &old[80..]), (new.len(), &new[80..]));
    // Encode options with a VTF input are refused, not dropped.
    let c = tmp.path().join("c.vtf");
    let mut cmd = prybar(tmp.path());
    cmd.args(["texture", s(&a), "-o", s(&c), "--format", "dxt5"]);
    let e = json(cmd, 2);
    assert!(
        e["error"]["message"].as_str().unwrap().contains("format"),
        "{e}"
    );
    assert!(!c.exists());
}

fn json_after(b: &std::path::Path) -> serde_json::Value {
    let flags = std::fs::read(b).unwrap();
    serde_json::json!(u32::from_le_bytes(flags[20..24].try_into().unwrap()))
}
