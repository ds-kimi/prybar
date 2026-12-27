//! Item preview images from Steam's CDN, downloaded once into a cache
//! folder so a list of hundreds of items does not refetch on each run.

use std::hash::{Hash as _, Hasher as _};
use std::path::{Path, PathBuf};

/// Previews Steam serves are well under this; a bigger body is not one.
const MAX_BYTES: u64 = 4 << 20;
/// The CDN copes with a few at once; a screen of cards must not open
/// twenty connections.
static GATE: crate::http::Gate = crate::http::Gate::new(4);

/// The cached file for `url`, downloading it first when missing. Only
/// https is fetched: the URL comes from Steam but is still outside input.
pub fn cached(url: &str, dir: &Path) -> Result<PathBuf, String> {
    let path = dir.join(name(url));
    if is_image(&path) {
        return Ok(path);
    }
    if !url.starts_with("https://") {
        return Err("preview is not an https link".into());
    }
    let bytes = crate::http::get(url, MAX_BYTES, &GATE).map_err(|e| e.message)?;
    // Kept, an error page would stand for the preview for good.
    image::guess_format(&bytes).map_err(|_| "the answer is not an image")?;
    crate::save::save(&path, &bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Looks at the first bytes only; the name says nothing (`.img`).
fn is_image(path: &Path) -> bool {
    let reader = image::ImageReader::open(path).and_then(|r| r.with_guessed_format());
    reader.is_ok_and(|r| r.format().is_some())
}

/// A stable file name per URL; the extension does not matter to the
/// image decoder, which reads the header.
fn name(url: &str) -> String {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    url.hash(&mut h);
    format!("{:016x}.img", h.finish())
}

#[cfg(test)]
mod tests {
    /// The `.invalid` host never resolves, so only the cache can answer.
    #[test]
    fn a_cached_file_counts_only_when_it_is_an_image() {
        let tmp = tempfile::tempdir().unwrap();
        let url = "https://cdn.invalid/preview.jpg";
        let file = tmp.path().join(super::name(url));
        std::fs::write(&file, b"<html>busy</html>").unwrap();
        assert!(super::cached(url, tmp.path()).is_err());
        std::fs::write(&file, b"\x89PNG\r\n\x1a\n").unwrap();
        assert_eq!(super::cached(url, tmp.path()), Ok(file));
    }
}
