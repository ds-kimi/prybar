use std::path::{Path, PathBuf};

use super::find::env;

/// The helper beside `prybar` and `prybar-mcp`.
pub const PROGRAM: &str = match cfg!(windows) {
    true => "prybar-motion.exe",
    false => "prybar-motion",
};

/// The helper: `PRYBAR_MOTION`, else the one beside this program. Never one
/// that a call names.
pub fn program() -> Option<PathBuf> {
    match env("PRYBAR_MOTION") {
        Some(set) => Some(set).filter(|p| p.is_file()),
        None => beside(&std::env::current_exe().ok()?),
    }
}

/// `exe` may be a link: beside it, else beside what it leads to.
fn beside(exe: &Path) -> Option<PathBuf> {
    let real = exe.canonicalize().ok();
    let both = [Some(exe), real.as_deref()].into_iter().flatten();
    let mut there = both.map(|e| e.with_file_name(PROGRAM));
    there.find(|p| p.is_file())
}

#[cfg(all(test, unix))]
mod tests {
    use super::{beside, PROGRAM};

    #[test]
    fn a_link_to_prybar_finds_it() {
        let dir = tempfile::tempdir().unwrap();
        let [bin, real] = ["bin", "real"].map(|n| dir.path().join(n));
        for d in [&bin, &real] {
            std::fs::create_dir(d).unwrap();
        }
        std::fs::write(real.join("prybar"), "").unwrap();
        std::os::unix::fs::symlink(real.join("prybar"), bin.join("prybar")).unwrap();
        assert_eq!(beside(&bin.join("prybar")), None);
        std::fs::write(real.join(PROGRAM), "").unwrap();
        assert!(beside(&bin.join("prybar")).is_some());
    }
}
