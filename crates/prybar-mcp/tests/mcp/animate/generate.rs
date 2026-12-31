use super::ask;
use serde_json::json;

/// The agent is told what to ask the user for; nothing is fetched.
#[tokio::test]
async fn a_missing_model_is_not_installed() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    let (bad, r, _) = ask("generate_motion", json!({ "prompt": "waves", "out": &out })).await;
    assert!(
        bad && r["error"].as_str().unwrap().contains("animate setup"),
        "{r}"
    );
    assert_eq!(r["kind"], "not_found");
    assert!(!out.exists());
}

#[tokio::test]
async fn arguments_are_checked_first() {
    let dir = tempfile::tempdir().unwrap();
    for (args, why) in [
        (json!({ "prompt": "waves", "out": "out" }), "out: "),
        (json!({ "prompt": " ", "out": dir.path() }), "prompt: "),
        (
            json!({ "prompt": "waves", "out": dir.path(), "overwrite": true }),
            "overwrite needs",
        ),
        (
            json!({ "prompt": "waves", "out": dir.path(), "model": "a.mdl" }),
            "model: ",
        ),
    ] {
        let (bad, r, _) = ask("generate_motion", args).await;
        assert!(bad && r["error"].as_str().unwrap().starts_with(why), "{r}");
    }
}

/// The price is seen before anything is sent, also with `overwrite`.
#[tokio::test]
async fn a_service_needs_a_yes() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["uthana", "meshy"] {
        let args =
            json!({ "prompt": "waves", "out": dir.path(), "provider": name, "overwrite": true });
        let (bad, r, _) = ask("generate_motion", args).await;
        let why = r["error"].as_str().unwrap();
        assert!(bad && why.starts_with("nothing was sent yet"), "{r}");
        assert!(why.contains("confirm: true") && why.contains("replaced"));
        assert_eq!(r["kind"], "usage");
    }
    let args = json!({ "prompt": "waves", "out": dir.path(), "provider": "x" });
    let (_, r, _) = ask("generate_motion", args).await;
    assert!(
        r["error"].as_str().unwrap().starts_with("provider: "),
        "{r}"
    );
}
