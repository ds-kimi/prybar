use std::path::{Path, PathBuf};

/// Without the `\\?\` Windows puts in front of a real path: Explorer and
/// the prompt take none.
pub fn plain(path: &Path) -> PathBuf {
    let text = path.to_str().and_then(|p| p.strip_prefix(r"\\?\"));
    match text.map(|t| (t.strip_prefix(r"UNC\"), t)) {
        Some((Some(share), _)) => PathBuf::from(format!(r"\\{share}")),
        Some((None, t)) if t.as_bytes().get(1) == Some(&b':') => PathBuf::from(t),
        _ => path.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::plain;
    use std::path::Path;

    #[test]
    fn only_the_prefix_goes() {
        let of = |p: &str| plain(Path::new(p)).to_str().unwrap().to_owned();
        assert_eq!(of(r"\\?\C:\a b\c"), r"C:\a b\c");
        assert_eq!(of(r"\\?\UNC\pc\share\c"), r"\\pc\share\c");
        for same in [r"\\?\Volume{1}\c", r"C:\a", "/home/a"] {
            assert_eq!(of(same), same);
        }
    }
}
