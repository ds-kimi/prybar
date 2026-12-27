use serde_json::{json, Value};

/// MCP allows only an object as structured content, and clients that check
/// it refuse the whole answer: a bare list goes under `items`.
pub fn object(value: Value) -> Value {
    match value {
        Value::Object(_) => value,
        list => json!({ "items": list }),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_list_is_sent_inside_an_object() {
        let r = crate::reply::reply(Ok(vec![1, 2]));
        let want = serde_json::json!({ "items": [1, 2] });
        assert_eq!(r.structured_content, Some(want));
    }
}
