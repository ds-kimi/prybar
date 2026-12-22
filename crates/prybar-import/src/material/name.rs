/// Longest name kept: file systems stop at 255 bytes with the extension
/// and whatever a texture's name adds.
const MAX: usize = 128;

/// `raw` as a material name relative to `$cdmaterials`: lower case, `/`
/// between folders, and only characters every tool takes. A dot goes too,
/// since studiomdl reads what follows it as an extension. Empty when
/// nothing usable is left.
pub fn clean(raw: &str) -> String {
    let lower = raw.trim().replace('\\', "/").to_lowercase();
    let path = lower.strip_prefix("materials/").unwrap_or(&lower);
    let path = path.strip_suffix(".vmt").unwrap_or(path);
    let folders = path.split('/').filter(|s| s.chars().any(|c| c != '.'));
    let safe = |c: char| match c {
        'a'..='z' | '0'..='9' | '_' | '-' | '/' => c,
        _ => '_',
    };
    let joined = folders.collect::<Vec<_>>().join("/");
    let name: String = joined.chars().map(safe).take(MAX).collect();
    match name.contains(|c: char| c.is_ascii_alphanumeric()) {
        true => name.trim_end_matches('/').to_owned(),
        false => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn names_become_paths_source_takes() {
        let cases = [
            ("Skin", "skin"),
            ("Dark Metal.001", "dark_metal_001"),
            ("materials\\Models\\Foo.vmt", "models/foo"),
            ("/../a/./b//c", "a/b/c"),
            ("caf\u{e9} \"x\"", "caf___x_"),
            ("\u{6750}\u{6599}", ""),
            ("..", ""),
        ];
        for (raw, want) in cases {
            assert_eq!(clean(raw), want, "{raw:?}");
        }
        assert_eq!(clean(&"a/".repeat(400)).len(), 127);
    }
}
