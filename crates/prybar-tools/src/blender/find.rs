use std::path::{Path, PathBuf};

use crate::ToolError;

/// The Blender to run: `PRYBAR_BLENDER`, `blender` in the config, `PATH`,
/// then where its installers put it. One that is set and not there is an
/// error, so a typo never runs another version.
pub fn find() -> Result<PathBuf, ToolError> {
    let env = std::env::var_os("PRYBAR_BLENDER").filter(|v| !v.is_empty());
    let set = match env {
        Some(path) => Some(("PRYBAR_BLENDER", PathBuf::from(path))),
        None => crate::config::load_default()?
            .blender
            .map(|path| ("`blender` in the config", path)),
    };
    if let Some((by, path)) = set {
        let bare = path.components().count() == 1;
        let found = Some(path.clone()).filter(|p| p.is_file());
        let found = found.or_else(|| on_path(&path).filter(|_| bare));
        let gone = || ToolError::NoBlender(format!("{by} is {}, which is no file", path.display()));
        return found.ok_or_else(gone);
    }
    let name = Path::new(if cfg!(windows) { "blender.exe" } else { "blender" });
    let found = on_path(name).or_else(|| installed().into_iter().find(|p| p.is_file()));
    found.ok_or_else(|| ToolError::NoBlender("Blender was not found".into()))
}

fn on_path(name: &Path) -> Option<PathBuf> {
    let dirs = std::env::var_os("PATH")?;
    let mut files = std::env::split_paths(&dirs).map(|d| d.join(name));
    files.find(|p| p.is_file())
}

/// The usual places, newest version first.
fn installed() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        let app = "Applications/Blender.app/Contents/MacOS/Blender";
        let home = std::env::var_os("HOME").map(|h| Path::new(&h).join(app));
        return std::iter::once(Path::new("/").join(app)).chain(home).collect();
    }
    let Some(programs) = std::env::var_os("ProgramFiles").filter(|_| cfg!(windows)) else {
        return Vec::new();
    };
    let all = std::fs::read_dir(Path::new(&programs).join("Blender Foundation"));
    let all = all.into_iter().flatten().flatten();
    let mut dirs: Vec<(Vec<u32>, PathBuf)> = all
        .map(|e| (version(&e.file_name().to_string_lossy()), e.path()))
        .collect();
    dirs.sort();
    let exe = |(_, dir): (_, PathBuf)| dir.join("blender.exe");
    dirs.into_iter().rev().map(exe).collect()
}

/// `Blender 4.10` as numbers: as text it would come before `Blender 4.9`.
fn version(folder: &str) -> Vec<u32> {
    let numbers = folder.split(|c: char| !c.is_ascii_digit());
    numbers.filter_map(|n| n.parse().ok()).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn versions_sort_as_numbers() {
        let v = super::version;
        assert!(v("Blender 4.10") > v("Blender 4.9"));
        assert!(v("Blender 5.0") > v("Blender 4.10"));
        assert!(v("Blender").is_empty());
    }
}
