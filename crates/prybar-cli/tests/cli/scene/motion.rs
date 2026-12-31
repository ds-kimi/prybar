use crate::fixture::{json, model, prybar};
use serde_json::Value;
use std::path::Path;
use tempfile::tempdir;

const NOD: &str = r#"{"v": 1, "name": "nod", "seconds": 1,
    "events": [{"t": 0.45, "sound": "A.B"}],
    "keys": [{"t": 0.5, "bone": "root", "move": [0, 0, 5]}]}"#;

/// `animate preview` of [`NOD`] with a.png in `tmp` as its picture.
fn preview(tmp: &Path, args: &[&str], code: i32) -> Value {
    let (mdl, spec) = (model(tmp, "a"), tmp.join("nod.json"));
    std::fs::write(&spec, NOD).unwrap();
    let mut cmd = prybar(tmp);
    cmd.args(["animate", "preview"]).arg(spec).arg("--like");
    cmd.arg(mdl).arg("-o").arg(tmp.join("a.png")).args(args);
    json(cmd, code)
}

#[test]
fn a_preview_is_a_strip_and_writes_no_model() {
    let tmp = tempdir().unwrap();
    let gif = tmp.path().join("a.gif");
    let r = preview(tmp.path(), &["--gif", gif.to_str().unwrap()], 0);
    let views = r["report"]["views"].as_array().unwrap();
    assert_eq!((views.len(), &r["report"]["width"]), (12, &1536.into()));
    let fired: Vec<_> = views.iter().filter(|v| v.get("events").is_some()).collect();
    assert_eq!(fired.len(), 1);
    assert_eq!(fired[0]["events"][0]["event"], "A.B");
    assert_eq!(
        (&r["made"]["name"], &r["made"]["frames"]),
        (&"nod".into(), &31.into())
    );
    assert!(std::fs::read(gif).unwrap().starts_with(b"GIF89a"));
    let png = image::open(tmp.path().join("a.png")).unwrap().into_rgba8();
    assert_eq!(png.pixels().next_back().unwrap().0, [176, 196, 222, 255]);
    let made = std::fs::read_dir(tmp.path().join("models"))
        .unwrap()
        .count();
    assert_eq!(made, 3);
}

/// Exact views and the path in numbers.
#[test]
fn a_trail_alone_is_one_moment() {
    let tmp = tempdir().unwrap();
    let r = preview(tmp.path(), &["--trail", "root"], 0);
    assert_eq!(r["report"]["views"].as_array().unwrap().len(), 4);
    let t = &r["report"]["trails"][0];
    assert_eq!((&t["name"], &t["length"]), (&"root".into(), &5.0.into()));
}

#[test]
fn wrong_motion_options_are_usage_errors() {
    let tmp = tempdir().unwrap();
    for (args, want) in [
        (&["--till", "3"][..], "0 to 1.00 seconds"),
        (&["--gif", "a.png"], "must end in .gif"),
        (&["--compare", "nope"], "`nope` not found"),
        (&["--trail", "nope"], "`nope` not found"),
    ] {
        let r = preview(tmp.path(), args, 2);
        let why = r["error"]["message"].as_str().unwrap();
        assert!(why.contains(want), "{why}");
    }
    let mut cmd = prybar(tmp.path());
    cmd.arg("render").arg(model(tmp.path(), "a"));
    cmd.args(["-o", "a.png", "--strip", "4"]);
    let r = json(cmd, 2);
    assert!(r["error"]["message"]
        .as_str()
        .unwrap()
        .contains("need a sequence"));
}
