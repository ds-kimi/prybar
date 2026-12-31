use prybar_mdl::ir::{BodyPart, SubModel, Vertex};

use crate::limb::body::{body, made};

/// The gun is drawn, the mag only with another choice, the rest never.
fn drawn() -> prybar_mdl::ir::ModelIr {
    let mut ir = body();
    let on = |bone: u8| SubModel {
        vertices: vec![Vertex {
            weights: vec![(bone, 1.0)],
            ..Vertex::default()
        }],
        ..SubModel::default()
    };
    ir.body_parts = vec![BodyPart {
        models: vec![on(0), on(1)],
        ..BodyPart::default()
    }];
    ir
}

#[test]
fn keys_that_nobody_sees_are_told() {
    let key = |bone: &str, more: &str| {
        let ask = format!(
            "\"seconds\": 1{more}, \"keys\": [{{\"t\": 1, \"bone\": \"{bone}\", \"move\": [0, 0, 1]}}]"
        );
        made(&drawn(), &ask).unwrap().warnings
    };
    assert!(key("gun", "").is_empty());
    let mag = key("mag", "");
    assert!(
        mag[0].contains("\"mag\"") && mag[0].contains("body group"),
        "{mag:?}"
    );
    let other = key("other", "");
    assert!(other[0].contains("no part of the mesh"), "{other:?}");
    // The player's hands go there in the game.
    assert!(key("R Forearm", "").is_empty());
    // A helper that carries what is drawn is no mistake.
    let follow = ", \"follow\": [{\"bones\": [\"gun\"], \"to\": \"other\"}]";
    assert!(key("other", follow).is_empty());
}
