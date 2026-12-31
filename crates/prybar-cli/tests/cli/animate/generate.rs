use crate::fixture::{json, model, prybar};
use assert_cmd::Command;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use tempfile::tempdir;

/// Stands in for `prybar-motion`: keeps the prompt it got, and moves a hip.
const HELPER: &str = r#"#!/bin/sh
cp prompt.txt "$1.prompt"
echo "$# $4 $5" >> "$1.args"
[ "$5" = 13 ] && { echo "prybar-motion: bad luck" >&2; exit 1; }
printf 'HIERARCHY\nROOT Hips\n{\nOFFSET 0 0 0\nCHANNELS 3 Xposition Yposition Zposition\nEnd Site\n{\nOFFSET 0 1 0\n}\n}\nMOTION\nFrames: 2\nFrame Time: 0.05\n0 0 0\n0 1 0\n' > "$3"
echo '{"model":"fake@1","unknown_words":["zorblax"]}'
"#;

fn generate(tmp: &Path, prompt: &str, args: &[&str]) -> Command {
    let helper = tmp.join("helper");
    std::fs::write(&helper, HELPER).unwrap();
    std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(tmp.join("m.gguf"), "x").unwrap();
    let mut cmd = prybar(tmp);
    cmd.env("PRYBAR_MOTION", helper)
        .env("PRYBAR_MOTION_MODEL", tmp.join("m.gguf"))
        .args(["animate", "generate", prompt, "-o"])
        .arg(tmp.join("out"))
        .args(args);
    cmd
}

/// The prompt reaches the helper letter for letter, whatever is in it.
#[test]
fn a_prompt_becomes_clips_with_a_spec_each() {
    let tmp = tempdir().unwrap();
    let prompt = "A person waves; $(touch x) \"é\"";
    let r = json(generate(tmp.path(), prompt, &["--seeds", "2"]), 0);
    let read = |name: &str| std::fs::read_to_string(tmp.path().join(name)).unwrap();
    assert_eq!(read("m.gguf.prompt"), prompt);
    assert_eq!(read("m.gguf.args"), "5 3 1\n5 3 2\n");
    assert_eq!(
        (&r["model"], &r["name"]),
        (&"fake@1".into(), &"waves_touch_x".into())
    );
    assert_eq!(r["unknown_words"][0], "zorblax");
    assert_eq!(r["clips"].as_array().unwrap().len(), 2);
    let spec: serde_json::Value = serde_json::from_str(&read("out/waves_touch_x_s2.json")).unwrap();
    assert_eq!(spec["base"]["bvh"], "waves_touch_x_s2.bvh");
    assert!(read("out/waves_touch_x_s2.bvh").starts_with("HIERARCHY"));
    // Work on a spec is not lost by asking again.
    json(generate(tmp.path(), prompt, &["--seeds", "1"]), 2);
    json(
        generate(
            tmp.path(),
            prompt,
            &["--overwrite", "--path", "0,0", "--path", "-1,2"],
        ),
        0,
    );
    assert!(read("m.gguf.args").ends_with("6 3 4\n"));
}

#[test]
fn what_is_wrong_is_told() {
    let tmp = tempdir().unwrap();
    let why = |args: &[&str], code: i32| {
        let r = json(generate(tmp.path(), "waves", args), code);
        r["error"]["message"].as_str().unwrap().to_owned()
    };
    assert!(why(&["--seed", "13"], 6).ends_with("bad luck"));
    assert!(why(&["--seconds", "11"], 2).starts_with("seconds: "));
    assert!(why(&["--seconds", "nan"], 2).starts_with("seconds: "));
    assert!(why(&["--seeds", "0"], 2).starts_with("seeds: "));
    assert!(why(&["--path", "0,0"], 2).starts_with("path: "));
    assert!(why(&["--name", "../x"], 2).starts_with("name: "));
    // A thing without legs.
    let mdl = model(tmp.path(), "a");
    assert_eq!(why(&["--like", "none.mdl"], 3), "not found: none.mdl");
    assert!(why(&["--like", mdl.to_str().unwrap()], 4).contains("leg"));
}

/// Neither asks the network.
#[test]
fn nothing_is_installed_by_itself() {
    let tmp = tempdir().unwrap();
    let run = |args: &[&str], code| {
        let mut cmd = prybar(tmp.path());
        cmd.arg("animate").args(args);
        json(cmd, code)
    };
    let r = run(&["setup"], 0);
    assert_eq!(
        (&r["ready"], &r["bytes"]),
        (&false.into(), &33_337_824.into())
    );
    assert_eq!(r["next"].as_array().unwrap().len(), 2);
    let r = run(&["generate", "waves", "-o", "out"], 3);
    let why = r["error"]["message"].as_str().unwrap();
    assert!(why.contains("prybar animate setup"), "{why}");
}
