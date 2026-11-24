//! Patch materials: a VMT that `include`s another and overrides keys.

use super::{normalize, vmt, Sources};

/// Patch chains deeper than this are cut: real ones have one level, and
/// a cycle (a patch including itself) must end.
const MAX_DEPTH: usize = 4;

/// The material's text, then the texts it patches, following `include`
/// up to [`MAX_DEPTH`] levels; each patch comes before what it patches
/// so its own keys win. The second value is the include path that could
/// not be read, if any.
pub fn texts(text: String, sources: &Sources) -> (Vec<String>, Option<String>) {
    let mut texts = vec![text];
    while texts.len() <= MAX_DEPTH {
        let Some(inc) = texts.last().and_then(|t| vmt::value(t, "include")) else {
            break;
        };
        let path = format!(
            "materials/{}.vmt",
            normalize(&inc).trim_start_matches("materials/")
        );
        match sources.read(&path) {
            Ok(Some(f)) => texts.push(String::from_utf8_lossy(&f.bytes).into_owned()),
            _ => return (texts, Some(path)),
        }
    }
    (texts, None)
}
