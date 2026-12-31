//! `animate preview`: its `problems`, and a second model in the picture.

use crate::fixture::{json, model, prybar};
use serde_json::Value;
use std::path::Path;
use tempfile::tempdir;

const UP: &str = r#"{"v": 1, "name": "up", "seconds": 1,
    "keys": [{"t": 0.5, "bone": "root", "move": [0, 0, 5]}]}"#;

fn preview(tmp: &Path, spec: &str, args: &[&str], code: i32) -> Value {
    let file = tmp.join("spec.json");
    std::fs::write(&file, spec).unwrap();
    let mut cmd = prybar(tmp);
    cmd.args(["animate", "preview"]).arg(file);
    cmd.arg("--like").arg(model(tmp, "a"));
    cmd.arg("-o").arg(tmp.join("p.png")).args(args);
    json(cmd, code)
}

/// One list for all that is wrong, there even when it is empty.
#[test]
fn problems_are_one_list() {
    let tmp = tempdir().unwrap();
    let r = preview(tmp.path(), UP, &[], 0);
    assert_eq!(r["problems"], Value::Array(Vec::new()), "{r}");
    let jump = UP.replace("[0, 0, 5]", "[0, 0, 9], \"ease\": \"hold\"");
    let r = preview(tmp.path(), &jump, &[], 0);
    let first = r["problems"][0].as_str().unwrap();
    assert!(first.starts_with("up: ") && first.contains("root"), "{r}");
}

#[test]
fn two_models_in_one_picture() {
    let tmp = tempdir().unwrap();
    let other = model(tmp.path(), "b");
    let other = other.to_str().unwrap();
    let down = tmp.path().join("down.json");
    std::fs::write(&down, UP.replace(", 5]", ", -5]")).unwrap();
    let height = |r: &Value| {
        let at = |k: &str| r["report"][k][2].as_f64().unwrap();
        at("bounds_max") - at("bounds_min")
    };
    let alone = height(&preview(tmp.path(), UP, &[], 0));
    let args = ["--other", other, "--other-spec", down.to_str().unwrap()];
    let both = height(&preview(tmp.path(), UP, &args, 0));
    assert!((both - alone - 5.0).abs() < 0.1, "{both} {alone}");
    preview(tmp.path(), UP, &args[2..], 2);
}
