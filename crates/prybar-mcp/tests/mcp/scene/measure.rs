use crate::client::{call, connect};
use crate::model::model;
use serde_json::json;

#[tokio::test]
async fn measure_model_checks_a_point_and_explains_mistakes() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let c = connect().await;
    let args = json!({ "model": mdl, "points": ["muzzle=1,2,3"], "probes": ["top:0,0"] });
    let (err, v) = call(&c, "measure_model", args).await;
    assert!(!err, "{v}");
    assert_eq!(v["points"][0]["position"], json!([1.0, 2.0, 3.0]));
    let qc = v["points"][0]["qc"].as_str().unwrap();
    assert!(qc.starts_with("$attachment \"muzzle\" "), "{qc}");
    assert_eq!(v["probes"][0]["view"], "top");
    let args = json!({ "model": mdl, "show": ["everything"] });
    let (err, v) = call(&c, "measure_model", args).await;
    assert!(
        err && v["error"].as_str().unwrap().contains("attachments"),
        "{v}"
    );
}

#[tokio::test]
async fn render_model_marks_positions_in_its_report() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let out = tmp.path().join("a.png");
    let args = json!({ "model": mdl, "out": out, "size": 256, "ruler": true, "show": ["origin"] });
    let c = connect().await;
    let (err, v) = call(&c, "render_model", args).await;
    assert!(!err, "{v}");
    assert_eq!(v["report"]["views"].as_array().unwrap().len(), 4);
    assert_eq!(v["report"]["views"][0]["across"]["axis"], "y");
    assert_eq!(v["report"]["markers"][0]["name"], "origin");
}
