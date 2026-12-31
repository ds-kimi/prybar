//! Names from a model file, made safe for a script.

/// As a part of a Lua string. `{` too, so that no name is filled in again.
pub fn quoted(text: &str) -> String {
    let one = |b: u8| match b {
        b' '..=b'~' if !matches!(b, b'"' | b'\\' | b'{') => char::from(b).to_string(),
        _ => format!("\\{b:03}"),
    };
    text.bytes().map(one).collect()
}

/// For a comment or a title.
pub fn plain(text: &str) -> String {
    let safe = |c: char| c.is_ascii_alphanumeric() || " _-.".contains(c);
    text.chars()
        .map(|c| if safe(c) { c } else { '_' })
        .collect()
}

/// A file and class name.
pub fn class(text: &str) -> String {
    let safe = |c: char| if c.is_ascii_alphanumeric() { c } else { '_' };
    let name = text.chars().map(safe).take(60).collect::<String>();
    format!("anim_{}", name.to_ascii_lowercase())
}
