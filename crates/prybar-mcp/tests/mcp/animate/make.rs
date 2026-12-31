use super::{ask, moving, nod};
use crate::model::model;
use serde_json::{json, Value};

#[tokio::test]
async fn with_out_it_writes_the_project() {
    let tmp = tempfile::tempdir().unwrap();
    let (mdl, out) = (model(tmp.path(), "a"), tmp.path().join("out"));
    let args = json!({ "model": mdl, "specs": [nod("nod"), nod("bow")], "out": out });
    let (err, v, images) = ask("animate_model", args).await;
    assert!(!err && images == 0, "{v}");
    let qc = std::fs::read_to_string(v["project"]["qc"].as_str().unwrap()).unwrap();
    assert!(qc.contains("$sequence \"nod\"") && qc.contains("$sequence \"bow\""));
    assert!(!v["sequences"][1]["qc_lines"].as_array().unwrap().is_empty());
    let mut one = json!({ "model": mdl, "specs": [nod("nod")], "out": out });
    let (err, v, _) = ask("animate_model", one.clone()).await;
    assert!(err && v["error"].as_str().unwrap().contains("bow"), "{v}");
    one["overwrite"] = json!(true);
    let (err, v, _) = ask("animate_model", one.clone()).await;
    assert!(
        err && v["error"].as_str().unwrap().contains("confirm"),
        "{v}"
    );
    one["confirm"] = json!(true);
    assert!(!ask("animate_model", one).await.0);
}

/// Every one of `cases` fails and says so.
async fn refused(cases: Vec<(Value, &str)>) {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    for (mut args, say) in cases {
        args["model"] = json!(mdl);
        let (err, v, _) = ask("animate_model", args).await;
        let why = v["error"].as_str().unwrap_or_default();
        assert!(err && why.contains(say), "{say}: {v}");
    }
}

#[tokio::test]
async fn mistakes_are_explained() {
    let (good, mut lost) = (nod("nod"), nod("nod"));
    lost["keys"][0]["bone"] = json!("rot");
    let out = std::env::temp_dir();
    let compile = json!({ "specs": [good], "compile": true });
    let (mut no_out, mut no_game) = (compile.clone(), compile);
    no_out["game"] = json!("g");
    no_game["out"] = json!(out);
    let look = |p: Value| json!({ "specs": [good], "preview": p });
    refused(vec![
        (json!({ "specs": [good, lost] }), "specs[1]"),
        (json!({ "specs": [] }), "1 to 16"),
        (json!({ "spec_files": ["nod.json"] }), "spec_files[0]"),
        (no_out, "out"),
        (no_game, "game"),
        (look(json!({ "size": 4096 })), "size"),
        (look(json!({ "file": out.join("a.txt") })), "preview.file"),
    ])
    .await;
}

/// An animation-only model: no picture, but the checks and notes are told.
#[tokio::test]
async fn nothing_to_draw_is_still_checked() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = moving(tmp.path());
    std::fs::write(mdl.with_extension("phy"), b"broken").unwrap();
    let mut spec = nod("nod");
    let (_, rig, _) = ask("describe_rig", json!({ "model": mdl })).await;
    spec["keys"][0]["bone"] = rig["bones"][0]["name"].clone();
    let args = json!({ "model": mdl, "specs": [spec] });
    let (err, v, images) = ask("animate_model", args).await;
    assert!(!err && images == 0, "{v}");
    assert_eq!(v["sequences"][0]["name"], "nod");
    assert!(v["picture"]["error"]
        .as_str()
        .unwrap()
        .contains("no meshes"));
    assert!(v["notes"].to_string().contains(".phy ignored"), "{v}");
}
