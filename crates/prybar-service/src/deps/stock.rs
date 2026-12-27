use super::{configured_games, Dep, DepOrigin, DepsOptions};
use std::path::{Path, PathBuf};

/// The folders that games searched with `opts` keep their VPKs in: their
/// own and, for Garry's Mod, `sourceengine` next to it.
pub(super) fn folders(opts: &DepsOptions) -> Vec<PathBuf> {
    let dirs = opts.game_dirs.clone().unwrap_or_else(configured_games);
    let shared = |d: &PathBuf| d.parent().map(|p| p.join("sourceengine"));
    let all = dirs.iter().cloned().chain(dirs.iter().filter_map(shared));
    all.filter_map(|d| std::fs::canonicalize(d).ok()).collect()
}

/// Whether players have `dep` with the game. A model named in one of its
/// VPKs, and all it needs from there, count as from "the package".
pub(super) fn is_stock(dep: &Dep, games: &[PathBuf]) -> bool {
    let mounted = |f: &Path| {
        let name = f.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let folder = f.parent().map(|p| p.to_path_buf());
        name.to_ascii_lowercase().ends_with("_dir.vpk")
            && folder.is_some_and(|d| games.contains(&d))
    };
    match dep.origin {
        DepOrigin::GameFolder | DepOrigin::GameVpk => true,
        DepOrigin::Package => (dep.file.as_ref())
            .and_then(|f| std::fs::canonicalize(f).ok())
            .is_some_and(|f| mounted(&f)),
        _ => false,
    }
}
