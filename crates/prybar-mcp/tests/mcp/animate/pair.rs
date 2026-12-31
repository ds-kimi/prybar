use super::{ask, nod};
use crate::model::model;
use serde_json::json;

/// With `out` too, what is wrong with the second model is told.
#[tokio::test]
async fn problems_of_both_are_told_with_out() {
    let tmp = tempfile::tempdir().unwrap();
    let (mdl, other) = (model(tmp.path(), "a"), model(tmp.path(), "b"));
    let jump = |name: &str| {
        let mut spec = nod(name);
        spec["keys"][0]["move"] = json!([0, 0, 9]);
        spec["keys"][0]["ease"] = json!("hold");
        spec
    };
    let args = json!({ "model": mdl, "specs": [jump("one")], "preview": { "strip": 3, "size": 256 },
        "other": { "model": other, "spec": jump("two") }, "out": tmp.path().join("out") });
    let (err, v, _) = ask("animate_model", args).await;
    assert!(!err, "{v}");
    let all = v["problems"].as_array().unwrap();
    let of = |name: &str| {
        let of = |p: &&serde_json::Value| p.as_str().unwrap().starts_with(name);
        all.iter().filter(of).count()
    };
    assert_eq!(of("one:"), of("two:"), "{all:?}");
    assert!(of("two:") > 0 && v["project"].is_object(), "{v}");
}

/// The second model with a spec of its own, and one list of all problems.
#[tokio::test]
async fn another_model_is_in_the_picture() {
    let tmp = tempfile::tempdir().unwrap();
    let (mdl, other) = (model(tmp.path(), "a"), model(tmp.path(), "b"));
    let mut down = nod("down");
    down["keys"][0]["move"] = json!([0, 0, -5]);
    let mut heights = Vec::new();
    for more in [json!(null), json!({ "model": other, "spec": down })] {
        let mut args = json!({ "model": mdl, "specs": [nod("nod")],
            "preview": { "strip": 3, "size": 256 } });
        if !more.is_null() {
            args["other"] = more;
        }
        let (err, v, images) = ask("animate_model", args).await;
        assert!(!err && images == 1, "{v}");
        assert_eq!(v["problems"], json!([]));
        let z = |k: &str| v["picture"]["report"][k][2].as_f64().unwrap();
        heights.push(z("bounds_max") - z("bounds_min"));
    }
    assert!((heights[1] - heights[0] - 5.0).abs() < 0.1, "{heights:?}");
}
