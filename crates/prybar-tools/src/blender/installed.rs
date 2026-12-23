use std::path::{Path, PathBuf};

/// The usual places, newest version first.
pub fn installed() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        let app = "Applications/Blender.app/Contents/MacOS/Blender";
        let home = std::env::var_os("HOME").map(|h| Path::new(&h).join(app));
        return std::iter::once(Path::new("/").join(app))
            .chain(home)
            .collect();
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
