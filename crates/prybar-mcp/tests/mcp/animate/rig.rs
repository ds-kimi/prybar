use super::{ask, moving};
use serde_json::json;

#[tokio::test]
async fn describe_rig_lists_bones_and_the_sequences_asked_for() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = moving(tmp.path());
    let (err, v, _) = ask("describe_rig", json!({ "model": mdl })).await;
    assert!(!err, "{v}");
    assert_eq!(v["bones"].as_array().unwrap().len(), 1);
    let name = v["sequences"][0]["name"].as_str().unwrap();
    let some = json!({ "model": mdl, "filter": name.to_uppercase() });
    let (_, v, _) = ask("describe_rig", some).await;
    assert_eq!(v["sequences"].as_array().unwrap().len(), 1, "{v}");
    let none = json!({ "model": mdl, "filter": "no such word" });
    let (_, v, _) = ask("describe_rig", none).await;
    assert_eq!(v["sequences"], json!([]));
    assert_eq!(v["sequences_total"], 1);
    assert_eq!(v["truncated"], false);
}

#[tokio::test]
async fn describe_rig_reads_a_sequence_and_checks_all() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = moving(tmp.path());
    let args = json!({ "model": mdl, "what": "checks" });
    let (err, v, _) = ask("describe_rig", args).await;
    assert!(!err && v["checked"] == 1, "{v}");
    let args = json!({ "model": mdl, "what": "beats", "sequence": "0" });
    let (err, v, _) = ask("describe_rig", args).await;
    assert!(!err && v["parts"].is_array() && v["frames"] == 3, "{v}");
    let args = json!({ "model": mdl, "what": "beats" });
    let (err, v, _) = ask("describe_rig", args).await;
    let why = v["error"].as_str().unwrap();
    assert!(err && why.contains("sequence"), "{v}");
    let (err, v, _) = ask("describe_rig", json!({})).await;
    assert!(err && v["kind"] == "usage", "{v}");
}

/// A client without resources gets the format too, and it is the same.
#[tokio::test]
async fn the_format_is_an_answer_and_a_resource() {
    use rmcp::model::{ReadResourceRequestParams, ResourceContents};
    let (err, v, _) = ask("describe_rig", json!({ "what": "format" })).await;
    assert!(!err && v["examples"]["follow"]["v"] == 1, "{v}");
    let client = crate::client::connect().await;
    let uri = "prybar://animate/schema";
    let list = client.list_all_resources().await.unwrap();
    assert!(list.iter().any(|r| r.uri == uri));
    let params = ReadResourceRequestParams::new(uri);
    let r = client.read_resource(params).await.unwrap();
    let ResourceContents::TextResourceContents { text, .. } = &r.contents[0] else {
        panic!("not text");
    };
    assert_eq!(serde_json::from_str::<serde_json::Value>(text).unwrap(), v);
}
