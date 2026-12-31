use super::addons::addons;
use super::workshop::workshop;
use super::{skip, Origin, LINK};
use crate::deps::Skipped;
use crate::texture::game_vpks;
use crate::{Result, ServiceError};
use std::path::{Path, PathBuf};

/// Folders of a game dir that hold content. Others (`addons`, `cache`,
/// `data`, `download`) are not files of the game itself.
const CONTENT: [&str; 9] = [
    "materials",
    "models",
    "sound",
    "particles",
    "maps",
    "lua",
    "scripts",
    "resource",
    "gamemodes",
];

/// One folder tree or package to search.
#[derive(Debug)]
pub struct Place {
    pub origin: Origin,
    /// The package, or the folder that paths are relative to.
    pub container: PathBuf,
    pub addon: Option<String>,
    /// Folders to walk; `None` for a package.
    pub trees: Option<Vec<PathBuf>>,
}

impl Place {
    pub fn package(origin: Origin, container: PathBuf) -> Self {
        Self {
            origin,
            container,
            addon: None,
            trees: None,
        }
    }
}

/// Everything `game_dir` can load from, in listing order.
pub fn places(game_dir: &Path, gmod: bool, skipped: &mut Vec<Skipped>) -> Result<Vec<Place>> {
    if !game_dir.is_dir() {
        let at = game_dir.display();
        return Err(ServiceError::NotFound(format!("game folder {at}")));
    }
    let top = children(game_dir).map_err(|e| ServiceError::io(game_dir, e))?;
    // A link that cannot be followed is no folder, but must be reported.
    let folder = |p: &PathBuf| p.is_dir() || p.is_symlink();
    let content = |p: &PathBuf| CONTENT.iter().any(|c| named(p, c)) && folder(p);
    let (links, trees): (Vec<PathBuf>, Vec<PathBuf>) =
        (top.iter().filter(|p| content(p)).cloned()).partition(|p| p.is_symlink());
    skipped.extend(links.iter().map(|p| skip(p, LINK)));
    let mut out = vec![Place {
        origin: Origin::GameFolder,
        container: game_dir.to_path_buf(),
        addon: None,
        trees: Some(trees),
    }];
    out.extend(game_vpks(game_dir).map(|p| Place::package(Origin::GameVpk, p)));
    for dir in top.iter().filter(|p| named(p, "addons") && folder(p)) {
        addons(dir, &mut out, skipped);
    }
    if gmod {
        workshop(game_dir, &mut out, skipped);
    }
    out.sort_by(|a, b| (a.origin, &a.container).cmp(&(b.origin, &b.container)));
    // A game folder called `sourceengine` is its own shared folder.
    out.dedup_by(|a, b| a.container == b.container);
    Ok(out)
}

fn named(path: &Path, name: &str) -> bool {
    path.file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case(name))
}

/// What a folder holds, sorted.
pub fn children(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = std::fs::read_dir(dir)?.map(|e| e.map(|e| e.path()));
    let mut out = entries.collect::<std::io::Result<Vec<_>>>()?;
    out.sort();
    Ok(out)
}
