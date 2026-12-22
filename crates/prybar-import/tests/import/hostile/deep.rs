use prybar_import::Error;
use serde_json::json;

use crate::support::{read, File};

/// Names multiply in every table, so long ones are refused first, and a
/// deep tree is walked once however many meshes hang from it.
#[test]
fn long_names_and_deep_trees_are_cheap() {
    let mut file = File::triangle();
    file.json["meshes"][0]["name"] = "x".repeat(600).into();
    assert!(matches!(read(&file), Err(Error::Invalid(_))));
    let mut file = File::triangle();
    let deep = 20_000;
    let chain = (0..deep).map(|i| json!({ "children": [i + 1] }));
    let mut nodes: Vec<_> = chain.collect();
    nodes.push(json!({ "children": (deep + 1..2 * deep).collect::<Vec<_>>() }));
    nodes.extend((deep + 1..2 * deep).map(|_| json!({ "name": "a/b", "mesh": 0 })));
    file.json["nodes"] = json!(nodes);
    let start = std::time::Instant::now();
    assert!(read(&file).is_ok());
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}
