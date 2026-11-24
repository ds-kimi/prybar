//! Patch materials: a VMT that `include`s another and overrides keys.

use super::{normalize, vmt, Sources};

/// The material's text, then the text it patches when it has an
/// `include`; the patch comes first so its own keys win. The second
/// value is the include path when it could not be read.
pub fn texts(text: String, sources: &Sources) -> (Vec<String>, Option<String>) {
    let Some(inc) = vmt::value(&text, "include") else {
        return (vec![text], None);
    };
    let path = format!(
        "materials/{}.vmt",
        normalize(&inc).trim_start_matches("materials/")
    );
    match sources.read(&path) {
        Ok(Some(f)) => (
            vec![text, String::from_utf8_lossy(&f.bytes).into_owned()],
            None,
        ),
        _ => (vec![text], Some(path)),
    }
}
