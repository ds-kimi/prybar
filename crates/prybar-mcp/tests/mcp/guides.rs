//! The agent guides are served as resources and named in the instructions,
//! so an agent with only the server can find the reskin tutorial.

use crate::client::connect;
use rmcp::model::{ReadResourceRequestParams, ResourceContents};

#[tokio::test]
async fn guides_are_listed_and_named_in_instructions() {
    let client = connect().await;
    let list = client.list_all_resources().await.unwrap();
    let uris: Vec<&str> = list.iter().map(|r| r.uri.as_str()).collect();
    for name in [
        "skins", "animate", "blender", "textures", "usecases", "errors",
    ] {
        let uri = format!("prybar://guides/{name}");
        assert!(uris.contains(&uri.as_str()), "{uri} not in {uris:?}");
    }
    let info = client.peer_info().unwrap();
    let text = info.instructions.as_deref().unwrap_or_default();
    assert!(text.contains("prybar://guides/skins"));
    assert!(text.contains("prybar://guides/blender"));
    assert!(text.contains("prybar://guides/animate"));
}

#[tokio::test]
async fn reading_a_guide_returns_its_markdown() {
    let client = connect().await;
    let params = ReadResourceRequestParams::new("prybar://guides/skins");
    let r = client.read_resource(params).await.unwrap();
    let ResourceContents::TextResourceContents { text, .. } = &r.contents[0] else {
        panic!("not text");
    };
    assert!(text.starts_with("# Reskin a model"));
    let missing = ReadResourceRequestParams::new("prybar://guides/nope");
    assert!(client.read_resource(missing).await.is_err());
}
