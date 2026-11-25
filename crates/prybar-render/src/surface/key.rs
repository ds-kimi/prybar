/// The cache key of a texture path: engine paths ignore case, slash
/// direction, empty and `.` segments, and `..` steps back, so every
/// spelling of one file decodes and counts against the budget once.
pub fn of(path: &str) -> String {
    let lower = path.trim().to_ascii_lowercase().replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for part in lower.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
}
