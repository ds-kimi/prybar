// limits: allow fns -- one helper for short runs of one command
mod bones;
// The stand-in for the helper is a shell script.
#[cfg(unix)]
mod generate;
mod look;
mod pair;

use super::fixture::{json, model, prybar};
use serde_json::Value;
use std::path::Path;
use tempfile::tempdir;

/// Runs `animate make` on the fixture model with `spec`.
fn make(tmp: &Path, spec: &str, args: &[&str], code: i32) -> Value {
    let (mdl, file) = (model(tmp, "a"), tmp.join("spec.json"));
    std::fs::write(&file, spec).unwrap();
    let mut cmd = prybar(tmp);
    cmd.args(["animate", "make"])
        .arg(file)
        .arg("--like")
        .arg(mdl);
    json(
        {
            cmd.args(args);
            cmd
        },
        code,
    )
}

const NOD: &str = r#"{"v": 1, "name": "nod", "seconds": 1, "loop": true, "activity": "ACT_NOD",
    "events": [{"t": 0.45, "sound": "A.B"}],
    "keys": [{"t": 0.5, "bone": "root", "move": [0, 0, 5]}]}"#;

#[test]
fn a_spec_becomes_a_project() {
    let tmp = tempdir().unwrap();
    let out = tmp.path().join("out");
    let to = ["-o", out.to_str().unwrap(), "--glb"];
    let r = make(tmp.path(), NOD, &to, 0);
    assert_eq!(
        (&r["sequences"][0]["frames"], &r["sequences"][0]["replaced"]),
        (&31.into(), &false.into())
    );
    let qc = std::fs::read_to_string(r["project"]["qc"].as_str().unwrap()).unwrap();
    for line in [
        "  activity \"ACT_NOD\" 1",
        "  { event 5004 14 \"A.B\" }",
        "  loop",
    ] {
        assert!(qc.lines().any(|l| l == line), "{line}\n{qc}");
        assert!(r["sequences"][0]["qc_lines"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l == line));
    }
    assert!(Path::new(r["glb"].as_str().unwrap()).is_file());
    assert!(r.get("lua").is_none(), "only when asked");
    moves(&out.join("a/nod.smd"));
}

#[test]
fn a_lua_example_on_request() {
    let tmp = tempdir().unwrap();
    let out = tmp.path().join("out");
    let r = make(tmp.path(), NOD, &["-o", out.to_str().unwrap(), "--lua"], 0);
    let file = Path::new(r["lua"][0].as_str().unwrap());
    let text = std::fs::read_to_string(file).unwrap();
    assert!(file.parent().unwrap().ends_with("lua/entities"), "{file:?}");
    assert!(text.contains("LookupSequence(\"nod\")"), "{text}");
}

/// Frame 15 is the key: the root 5 units up, in model space.
fn moves(smd: &Path) {
    let smd = std::fs::read_to_string(smd).unwrap();
    let at = |frame: &str| -> f32 {
        let line = smd.lines().skip_while(|l| *l != frame).nth(1).unwrap();
        line.split_whitespace().nth(3).unwrap().parse().unwrap()
    };
    assert!((at("time 15") - at("time 0") - 5.0).abs() < 1e-4);
    assert!((at("time 30") - at("time 0")).abs() < 1e-5);
}

/// A second one alone would lose the first; both at once are one project.
#[test]
fn two_specs_are_one_project() {
    let tmp = tempdir().unwrap();
    let out = tmp.path().join("out");
    let to = ["-o", out.to_str().unwrap()];
    make(tmp.path(), NOD, &to, 0);
    let first = tmp.path().join("first.json");
    std::fs::write(&first, NOD).unwrap();
    let shake = NOD.replace("\"nod\"", "\"shake\"");
    let r = make(tmp.path(), &shake, &to, 2);
    assert!(r["error"]["message"].as_str().unwrap().contains("\"nod\""));
    let r = make(
        tmp.path(),
        &shake,
        &[first.to_str().unwrap(), to[0], to[1]],
        0,
    );
    assert_eq!(r["sequences"][1]["name"], "nod");
    let qc = std::fs::read_to_string(r["project"]["qc"].as_str().unwrap()).unwrap();
    assert!(qc.contains("$sequence \"nod\"") && qc.contains("$sequence \"shake\""));
}

/// Written again it is ours; changed by hand it is not.
#[test]
fn a_qc_changed_by_hand_is_kept() {
    let tmp = tempdir().unwrap();
    let out = tmp.path().join("out");
    let to = ["-o", out.to_str().unwrap()];
    make(tmp.path(), NOD, &to, 0);
    let r = make(tmp.path(), NOD, &to, 0);
    std::fs::write(r["project"]["qc"].as_str().unwrap(), "// mine").unwrap();
    make(tmp.path(), NOD, &to, 2);
    make(tmp.path(), NOD, &[&to[..], &["--overwrite"]].concat(), 0);
}

#[test]
fn a_check_writes_nothing_and_errors_have_codes() {
    let tmp = tempdir().unwrap();
    let r = make(tmp.path(), NOD, &["--check-only"], 0);
    assert!(r.get("project").is_none() && !tmp.path().join("a").exists());
    let bad = NOD.replace("\"root\"", "\"roof\"");
    let r = make(tmp.path(), &bad, &["--check-only"], 4);
    let why = r["error"]["message"].as_str().unwrap();
    assert!(
        why.contains("keys[0].bone") && why.contains("mean \"root\"?"),
        "{why}"
    );
    let gone = [
        "animate",
        "make",
        "no.json",
        "--like",
        "no.mdl",
        "--check-only",
    ];
    prybar(tmp.path()).args(gone).assert().code(3);
    prybar(tmp.path()).args(&gone[..5]).assert().code(2);
}

#[test]
fn rig_and_schema_are_json() {
    let tmp = tempdir().unwrap();
    let mut cmd = prybar(tmp.path());
    cmd.args(["animate", "rig"]).arg(model(tmp.path(), "a"));
    assert_eq!(json(cmd, 0)["bones"][0]["name"], "root");
    let mut cmd = prybar(tmp.path());
    cmd.args(["animate", "schema"]);
    assert_eq!(json(cmd, 0)["examples"]["keys"]["v"], 1);
}
