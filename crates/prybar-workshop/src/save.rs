use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Writes aside, then renames, so a reader never sees half a file. The
/// side file is this call's own: two writers sharing one would publish
/// each other's half-written bytes.
pub fn save(file: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let (pid, n) = (std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let part = file.with_extension(format!("{pid}-{n}.part"));
    std::fs::write(&part, bytes)
        .and_then(|()| std::fs::rename(&part, file))
        .inspect_err(|_| drop(std::fs::remove_file(&part)))
}

#[cfg(test)]
mod tests {
    use super::save;

    /// Another process is halfway through the same file: its bytes are
    /// neither published nor taken away from it.
    #[test]
    fn another_writers_half_file_is_left_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let (file, half) = (tmp.path().join("a.img"), tmp.path().join("a.part"));
        std::fs::write(&half, b"hal").unwrap();
        save(&file, b"whole").unwrap();
        save(&file, b"newer").unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), b"newer");
        assert_eq!(std::fs::read(&half).unwrap(), b"hal");
        let left = std::fs::read_dir(tmp.path()).unwrap().count();
        assert_eq!(left, 2, "no side file of its own stays behind");
    }
}
