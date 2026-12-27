//! Workshop form rules, from the limits Steam puts on an item.

/// Steam counts both in bytes of UTF-8, and refuses more.
const TITLE_MAX: usize = 128;
const DESCRIPTION_MAX: usize = 7999;

pub fn title(text: &str) -> Option<&'static str> {
    let n = text.trim().len();
    if n == 0 {
        return Some("Give the addon a title.");
    }
    (n > TITLE_MAX)
        .then_some("Keep the title to 128 characters or fewer; an accented letter counts as two.")
}

pub fn description(text: &str) -> Option<&'static str> {
    (text.len() > DESCRIPTION_MAX).then_some(
        "Keep the description to 7999 characters or fewer; an accented letter counts as two.",
    )
}

pub fn tags(text: &str) -> Option<&'static str> {
    let empty = text.split(',').any(|t| t.trim().is_empty());
    (!text.trim().is_empty() && empty)
        .then_some("Separate tags with single commas, like model, prop.")
}

#[cfg(test)]
mod tests {
    use super::{description, title};

    #[test]
    fn text_is_measured_in_bytes() {
        assert_eq!(title(&"a".repeat(128)), None);
        assert!(title(&"é".repeat(65)).is_some());
        assert_eq!(description(&"a".repeat(7999)), None);
        assert!(description(&"a".repeat(8000)).is_some());
        assert!(description(&"é".repeat(4000)).is_some());
    }
}
