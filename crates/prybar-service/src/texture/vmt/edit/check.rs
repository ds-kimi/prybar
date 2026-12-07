//! What an edit may write.

/// Keys and values the KeyValues text form can hold.
pub fn check(key: &str, value: Option<&str>) -> Result<(), String> {
    let bad = |s: &str| s.contains(['"', '\n', '\r']);
    if key.trim().is_empty() || bad(key) || key.contains(['{', '}', ' ', '\t']) {
        return Err(format!("{key:?} is not a usable VMT key"));
    }
    match value {
        Some(v) if bad(v) => Err(format!(
            "VMT values cannot hold quotes or line breaks: {v:?}"
        )),
        _ => Ok(()),
    }
}
