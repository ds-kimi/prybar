use std::path::{Component, Path, PathBuf};

/// Names Windows maps to devices whatever the extension: writing
/// `con.lua` opens the console instead of a file.
const DEVICES: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
    "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];

/// Archive entry names are attacker-controlled, so only plain relative
/// components may reach the filesystem. `:` is refused because Windows
/// reads it as a drive prefix or an alternate data stream.
pub fn safe_join(root: &Path, rel: &str) -> Option<PathBuf> {
    let mut out = root.to_path_buf();
    let mut any = false;
    for part in rel.split(['/', '\\']) {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." || part.contains([':', '\0']) || (cfg!(windows) && !portable(part)) {
            return None;
        }
        out.push(part);
        any = true;
    }
    any.then_some(out)
}

/// What Windows cannot create or opens as a device. Archives are only
/// held to it on Windows: elsewhere `sound/aux/beep.wav` is a real file.
fn portable(part: &str) -> bool {
    let stem = part.split('.').next().unwrap_or(part).to_ascii_lowercase();
    !part.contains(|c: char| c.is_control() || ":<>\"|?*".contains(c))
        && !part.ends_with(['.', ' '])
        && !DEVICES.contains(&stem.trim_end())
}

/// A folder name built from text someone else chose (a Workshop title):
/// unsafe characters become `_`, length is capped, and `fallback` is used
/// when nothing usable remains.
pub fn safe_name(text: &str, fallback: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| match c.is_alphanumeric() || " -_.()[]".contains(c) {
            true => c,
            false => '_',
        })
        .take(64)
        .collect();
    let trimmed = cleaned.trim_matches(['.', ' ', '_']);
    match portable(trimmed) && !trimmed.is_empty() {
        true => trimmed.to_string(),
        false => fallback.to_string(),
    }
}

/// Whether `path` stays on this computer. Windows UNC and device paths do
/// not: opening `\\host\share` sends the user's NTLM credentials to that
/// host, and an agent or a file can be made to name one.
pub fn is_local(path: &Path) -> bool {
    use std::path::Prefix;
    match path.components().next() {
        Some(Component::Prefix(p)) => matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)),
        // `\??\UNC\host` has a root and no prefix to Rust.
        Some(Component::RootDir) => !cfg!(windows),
        _ => true,
    }
}
