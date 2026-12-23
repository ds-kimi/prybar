/// `path` as the QC spells it, seen from the folder of the main QC, with
/// `/` and without `.` parts. `None` when it leaves that folder: nothing
/// is ever read or written outside.
pub fn inside(folder: &str, path: &str) -> Option<String> {
    // Both are the QC's own words.
    let (folder, path) = (folder.replace('\\', "/"), path.replace('\\', "/"));
    // Drives, macros (`$name$`) and what no file system takes.
    let odd = |c: char| c.is_control() || ":*?\"<>|$".contains(c);
    if [&folder, &path]
        .iter()
        .any(|p| p.starts_with('/') || p.contains(odd))
    {
        return None;
    }
    let mut out: Vec<&str> = Vec::new();
    for part in folder.split('/').chain(path.split('/')) {
        match part {
            "" | "." => {}
            ".." => drop(out.pop()?),
            // Windows drops them, which would make two names one.
            part if part.ends_with(['.', ' ']) => return None,
            part => out.push(part),
        }
    }
    (!out.is_empty()).then(|| out.join("/"))
}

/// The name of a file without folder and extension, lower case.
pub fn stem(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let name = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    name.to_lowercase()
}

/// `path` with `ending` when it has none, as studiomdl looks for it.
pub fn with_ending(path: String, ending: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(&path);
    match name.contains('.') {
        true => path,
        false => format!("{path}.{ending}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_stay_inside() {
        let at = |p: &str| inside("a/b", p);
        assert_eq!(at("..\\c.smd").as_deref(), Some("a/c.smd"));
        assert_eq!(at("./c.smd").as_deref(), Some("a/b/c.smd"));
        for bad in ["../../../c", "/etc/x", "C:\\x", "$name$.smd", "x.", ""] {
            assert!(at(bad).is_none() || bad.is_empty(), "{bad}");
        }
        assert_eq!(inside("a\\b", "c").as_deref(), Some("a/b/c"));
        for bad in ["..\\..\\x", "C:\\x", "/x"] {
            assert!(inside(bad, "c").is_none(), "{bad}");
        }
        assert_eq!(stem("x\\Body.v2.SMD"), "body.v2");
        assert_eq!(with_ending("a.b/walk".into(), "smd"), "a.b/walk.smd");
    }
}
