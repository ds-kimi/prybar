use super::super::fixture::{json, model, prybar};
use serde_json::{json as value, Value};
use std::path::PathBuf;
use tempfile::{tempdir, TempDir};

const LID: &str = r#"{"v": 1, "bones": [{"name": "lid", "pivot": [0, 0, 1]}]}"#;
const OPEN: &str = r#"{"v": 1, "name": "open", "seconds": 1,
    "keys": [{"t": 1, "bone": "lid", "turn": {"axis": "x", "deg": 90}}]}"#;

/// A folder with the fixture model and both files.
fn folder() -> (TempDir, PathBuf) {
    let tmp = tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    std::fs::write(tmp.path().join("lid.json"), LID).unwrap();
    std::fs::write(tmp.path().join("open.json"), OPEN).unwrap();
    (tmp, mdl)
}

/// `prybar animate <args>` in there, where MDL is the model.
fn run((tmp, mdl): &(TempDir, PathBuf), args: &str, code: i32) -> Value {
    let mut cmd = prybar(tmp.path());
    cmd.current_dir(tmp.path()).arg("animate");
    for a in args.split(' ') {
        match a {
            "MDL" => cmd.arg(mdl),
            _ => cmd.arg(a),
        };
    }
    json(cmd, code)
}

#[test]
fn pieces_are_listed_and_a_bone_is_tried() {
    let at = folder();
    let r = run(&at, "bones MDL -o p.png", 0);
    assert!(r["pieces"][0]["id"] == 1 && r["bones"].is_null());
    assert!(at.0.path().join("p.png").is_file());
    let r = run(&at, "bones MDL --spec lid.json", 0);
    assert_eq!(r["bones"]["added"][0]["name"], "lid");
    let r = run(&at, "rig MDL --bones lid.json", 0);
    let rig = r["bones"].as_array().unwrap();
    assert_eq!(rig.last().unwrap()["name"], "lid");
}

/// Without a compile in between.
#[test]
fn a_bone_is_added_and_moved_in_one_project() {
    let at = folder();
    run(&at, "make open.json --like MDL -o out", 4);
    let r = run(&at, "make open.json --like MDL --bones lid.json -o out", 0);
    let qc = at.0.path().join(r["project"]["qc"].as_str().unwrap());
    let qc = std::fs::read_to_string(qc).unwrap();
    assert!(qc.contains("$definebone \"lid\"") && qc.contains("$sequence \"open\""));
    // Without the file the bone would be gone from that project.
    let r = run(&at, "make --like MDL --bones lid.json -o alone", 0);
    assert!(r["sequences"].as_array().unwrap().is_empty());
    std::fs::write(at.0.path().join("nod.json"), super::NOD).unwrap();
    let r = run(&at, "make nod.json --like MDL -o alone", 2);
    let why = r["error"]["message"].as_str().unwrap();
    assert!(why.contains("the bone \"lid\""), "{why}");
    let r = run(&at, "make --like MDL --bones lid.json --check-only", 0);
    assert_eq!(r["bones"]["added"][0]["at"], value!([0.0, 0.0, 1.0]));
}
