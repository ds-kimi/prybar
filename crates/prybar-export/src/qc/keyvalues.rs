use super::sanitize::balanced;

/// What goes between the braces of a `$keyvalues` or a sequence's
/// `keyvalues`. studiomdl stores it wrapped in `mdlkeyvalue { }`; written
/// with the wrap it would be wrapped again, and the game would not find
/// the `prop_data` inside. `None` when there is nothing safe to write.
pub fn body(text: &str) -> Option<&str> {
    let text = text.trim_matches(blank);
    let inner = text.strip_prefix("mdlkeyvalue").and_then(|t| {
        let t = t.trim_start_matches(blank).strip_prefix('{')?;
        t.strip_suffix('}').filter(|t| balanced(t))
    });
    let body = inner.unwrap_or(text).trim_matches(blank);
    (!body.is_empty() && balanced(body)).then_some(body)
}

fn blank(c: char) -> bool {
    c.is_whitespace() || c == '\0'
}

#[cfg(test)]
mod tests {
    use super::body;

    /// As stored in `models/props_junk/wood_crate001a.mdl`.
    #[test]
    fn the_wrap_of_studiomdl_is_taken_off() {
        let stored = "mdlkeyvalue\n{\nprop_data {\n\"base\" \"Wooden.Medium\"  }\n}\n\0";
        assert_eq!(
            body(stored),
            Some("prop_data {\n\"base\" \"Wooden.Medium\"  }")
        );
        assert_eq!(body("prop_data { }"), Some("prop_data { }"));
        assert_eq!(body("mdlkeyvalue\n{\n}\n"), None);
        assert_eq!(body(" \0"), None);
        // Not one block: taking the ends off would leave two halves.
        let two = "mdlkeyvalue { a } b { c }";
        assert_eq!(body(two), Some(two));
        assert_eq!(body("a } $evil {"), None);
    }
}
