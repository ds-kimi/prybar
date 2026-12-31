use super::{ask, nod};
use crate::model::model;
use serde_json::json;

#[tokio::test]
async fn without_out_there_is_a_picture_and_no_file() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let files = || std::fs::read_dir(tmp.path()).unwrap().count();
    let before = files();
    let args = json!({ "model": mdl, "specs": [nod("nod")], "beats": true });
    let (err, v, images) = ask("animate_model", args).await;
    assert!(!err, "{v}");
    assert_eq!((images, files()), (1, before));
    assert_eq!(v["sequences"][0]["frames"], 31);
    assert_eq!(
        v["picture"]["report"]["views"].as_array().unwrap().len(),
        12
    );
    assert_eq!(v["beats"]["sequence"], "nod");
    assert!(v["project"].is_null());
}

/// The second takes the first as its base, and is the one drawn.
#[tokio::test]
async fn the_last_spec_is_drawn_as_the_preview_says() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    let (png, gif) = (tmp.path().join("p.png"), tmp.path().join("p.gif"));
    let twice = json!({ "v": 1, "name": "twice", "base": { "sequence": "nod", "speed": 2 } });
    let file = tmp.path().join("nod.json");
    std::fs::write(&file, nod("nod").to_string()).unwrap();
    let args = json!({ "model": mdl, "spec_files": [file], "specs": [twice],
        "preview": { "strip": 3, "size": 256, "file": png, "gif": gif } });
    let (err, v, _) = ask("animate_model", args).await;
    assert!(!err, "{v}");
    let views = v["picture"]["report"]["views"].as_array().unwrap();
    assert_eq!((views.len(), &views[2]["sequence"]), (3, &json!("twice")));
    assert_eq!(&std::fs::read(&png).unwrap()[1..4], b"PNG");
    assert_eq!(&std::fs::read(&gif).unwrap()[..3], b"GIF");
}

#[tokio::test]
async fn render_model_explains_mistakes_over_time() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = model(tmp.path(), "a");
    for (args, say) in [
        (json!({ "strip": 4 }), "need a sequence"),
        (json!({ "strip": 4, "frame": 2 }), "frame"),
        (json!({ "gif": mdl }), ".gif"),
        (json!({ "gif": tmp.path().join("bare") }), ".gif"),
    ] {
        let mut args = args;
        (args["model"], args["inline"]) = (json!(mdl), json!(true));
        let (err, v, _) = ask("render_model", args).await;
        assert!(
            err && v["error"].as_str().unwrap().contains(say),
            "{say}: {v}"
        );
    }
}
