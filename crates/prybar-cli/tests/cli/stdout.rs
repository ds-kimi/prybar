//! What an agent reads on stdout when a run goes wrong.

use super::fixture::{json, prybar};
use std::path::Path;
use std::process::{Command, Stdio};

#[test]
fn refused_arguments_are_a_json_error() {
    let cases: [&[&str]; 4] = [
        &["frobnicate"],
        &["inspect"],
        &["import", "a.glb", "-o", "out", "--compile"],
        &["render", "a.mdl", "-o", "a.png", "--size", "big"],
    ];
    for args in cases {
        let mut cmd = prybar(Path::new("."));
        cmd.args(args);
        let v = json(cmd, 2);
        assert_eq!(v["error"]["code"], 2, "{args:?}: {v}");
        assert!(!v["error"]["message"].as_str().unwrap().is_empty());
    }
    let plain = prybar(Path::new(".")).arg("inspect").assert().code(2);
    assert!(plain.get_output().stdout.is_empty());
}

#[test]
fn a_reader_that_left_is_no_crash() {
    for flags in [
        &["publish", "--games"][..],
        &["publish", "--games", "--json"],
    ] {
        let mut run = Command::new(assert_cmd::cargo::cargo_bin("prybar"))
            .args(flags)
            .env("PRYBAR_NO_UPDATE_CHECK", "1")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        // Closed before the program can have written anything of note.
        drop(run.stdout.take());
        assert_eq!(run.wait().unwrap().code(), Some(0), "{flags:?}");
    }
}
