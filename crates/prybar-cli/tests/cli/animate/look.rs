//! `animate beats`, `animate check` and the `checks` of `make`.

use crate::fixture::{json, model, prybar};
use serde_json::Value;
use std::path::Path;
use tempfile::tempdir;

/// `args` with the fixture model after the first two.
fn run(tmp: &Path, args: &[&str], code: i32) -> Value {
    let mut cmd = prybar(tmp);
    cmd.args(&args[..2]).arg(model(tmp, "a")).args(&args[2..]);
    json(cmd, code)
}

#[test]
fn beats_of_a_spec() {
    let tmp = tempdir().unwrap();
    let spec = tmp.path().join("up.json");
    let up = r#"{"v": 1, "name": "up", "seconds": 1,
        "keys": [{"t": 0.5, "bone": "root", "move": [0, 0, 5]}]}"#;
    std::fs::write(&spec, up).unwrap();
    let spec = ["--spec", spec.to_str().unwrap()];
    let r = run(tmp.path(), &["animate", "beats", spec[0], spec[1]], 0);
    let part = &r["parts"][0];
    assert_eq!(
        (&r["sequence"], &part["bone"]),
        (&"up".into(), &"root".into())
    );
    assert!(part["beats"][0]["units"].as_f64().unwrap() > 4.9, "{r}");
    run(tmp.path(), &["animate", "beats"], 2);
    run(tmp.path(), &["animate", "beats", "--sequence", "none"], 2);
}

#[test]
fn a_jump_is_told_when_it_is_made() {
    let tmp = tempdir().unwrap();
    let spec = tmp.path().join("jump.json");
    let jump = r#"{"v": 1, "name": "jump", "seconds": 1, "keys": [
        {"t": 0, "bone": "root", "move": [0, 0, 0]},
        {"t": 0.5, "bone": "root", "move": [0, 0, 9], "ease": "hold"}]}"#;
    std::fs::write(&spec, jump).unwrap();
    let mut cmd = prybar(tmp.path());
    cmd.args(["animate", "make", "--check-only"]).arg(spec);
    cmd.arg("--like").arg(model(tmp.path(), "a"));
    let r = json(cmd, 0);
    let found = &r["sequences"][0]["checks"][0];
    assert_eq!(
        (&found["check"], &found["bone"]),
        (&"jump".into(), &"root".into())
    );
    assert_eq!(
        (&found["frame"], &found["amount"]),
        (&15.into(), &9.0.into())
    );
    let all = run(tmp.path(), &["animate", "check"], 0);
    assert_eq!(
        (&all["checked"], &all["sequences"]),
        (&0.into(), &Value::Array(Vec::new()))
    );
}
