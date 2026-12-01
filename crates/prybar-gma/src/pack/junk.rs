/// Files the OS or a version control tool leaves in a folder. Nobody
/// means to ship them and the whitelist would refuse the whole pack, so
/// they are skipped quietly, as gmad users expect.
const FILES: [&str; 3] = ["thumbs.db", "desktop.ini", ".ds_store"];
const DIRS: [&str; 4] = [".git", ".svn", ".hg", "__macosx"];

/// `rel` is the lowercased archive path.
pub fn is_junk(rel: &str) -> bool {
    let mut parts = rel.split('/');
    let name = parts.next_back().unwrap_or(rel);
    FILES.contains(&name) || name.starts_with("._") || parts.any(|d| DIRS.contains(&d))
}
