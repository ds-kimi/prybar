use super::{ask, nod};
use crate::model::model;
use serde_json::json;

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

#[tokio::test]
async fn mistakes_are_explained() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let mut lost = nod("nod");
    lost["keys"][0]["bone"] = json!("rot");
    let good = nod("nod");
    for (args, say) in [
        (json!({ "specs": [good, lost] }), "specs[1]"),
        (json!({ "specs": [] }), "1 to 16"),
        (json!({ "spec_files": ["nod.json"] }), "spec_files[0]"),
        (
            json!({ "specs": [good], "compile": true, "game": "g" }),
            "out",
        ),
        (
            json!({ "specs": [good], "compile": true, "out": tmp.path() }),
            "game",
        ),
        (
            json!({ "specs": [good], "preview": { "size": 4096 } }),
            "size",
        ),
        (
            json!({ "specs": [good], "preview": { "file": "/a.txt" } }),
            "preview.file",
        ),
    ] {
        let mut args = args;
        args["model"] = json!(mdl);
        let (err, v, _) = ask("animate_model", args).await;
        assert!(
            err && v["error"].as_str().unwrap().contains(say),
            "{say}: {v}"
        );
    }
}
