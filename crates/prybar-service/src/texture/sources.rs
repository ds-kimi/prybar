//! Where textures are searched, in engine order.

use crate::package::Package;
use crate::source::ModelRef;
use crate::Result;
use serde::Serialize;
use std::path::PathBuf;

enum Src {
    Folder(PathBuf),
    Package(Box<Package>),
}

struct Root {
    src: Src,
    place: Place,
    /// The folder or package path, for reports.
    label: String,
}

/// What kind of root a file came from: the model's own tree or package,
/// or a configured game (its folder or one of its VPKs). Bundles and
/// dependency lists tell custom content from stock game files with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Loose,
    Package,
    GameFolder,
    GameVpk,
}

/// Ordered search roots; each is a game-style tree holding `materials/`.
pub struct Sources {
    roots: Vec<Root>,
}

/// A file read from one root, with a label saying which.
pub struct Found {
    pub bytes: Vec<u8>,
    pub location: String,
    pub place: Place,
    /// The file on disk, or the package holding it.
    pub file: PathBuf,
}

/// Where a file is, without its bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Located {
    pub location: String,
    pub place: Place,
    /// The file on disk, or the package holding it.
    pub file: PathBuf,
}

impl Sources {
    /// The model's own tree (disk folder above `models/`, or its package),
    /// then every configured game folder and its VPKs. Packages that fail to
    /// open are skipped: one broken VPK should not hide the others.
    pub fn for_model(arg: &str, game_dirs: &[PathBuf]) -> Sources {
        let mut roots: Vec<(Src, Place)> = Vec::new();
        let pkg = |p| Src::Package(Box::new(p));
        match ModelRef::parse(arg) {
            ModelRef::Path(p) => {
                roots.extend(super::roots::tree_root(&p).map(|d| (Src::Folder(d), Place::Loose)))
            }
            ModelRef::Packed { package, .. } => {
                roots.extend(Package::open(&package).map(|p| (pkg(p), Place::Package)))
            }
        }
        for dir in game_dirs {
            roots.push((Src::Folder(dir.clone()), Place::GameFolder));
            roots.extend(
                super::roots::game_vpks(dir)
                    .filter_map(|p| Package::open(&p).ok())
                    .map(|p| (pkg(p), Place::GameVpk)),
            );
        }
        let root = |(src, place): (Src, Place)| {
            let label = match &src {
                Src::Folder(d) => d.display().to_string(),
                Src::Package(p) => p.path().display().to_string(),
            };
            Root { src, place, label }
        };
        let roots = roots.into_iter().map(root).collect();
        Sources { roots }
    }

    /// First root holding `path` (already normalized, `/`-separated).
    pub fn read(&self, path: &str) -> Result<Option<Found>> {
        for root in &self.roots {
            let (bytes, file) = match &root.src {
                Src::Folder(dir) => {
                    let file = super::roots::file(dir, path);
                    match file.and_then(|f| std::fs::read(&f).ok().map(|b| (b, f))) {
                        Some(found) => found,
                        None => continue,
                    }
                }
                Src::Package(p) => match p.read(path)? {
                    Some(b) => (b, p.path().to_path_buf()),
                    None => continue,
                },
            };
            return Ok(Some(Found {
                bytes,
                location: root.label.clone(),
                place: root.place,
                file,
            }));
        }
        Ok(None)
    }

    /// Where `path` is without reading it.
    pub fn locate(&self, path: &str) -> Option<Located> {
        self.roots.iter().find_map(|root| {
            let file = match &root.src {
                Src::Folder(dir) => super::roots::file(dir, path)?,
                Src::Package(p) => p.contains(path).then(|| p.path().to_path_buf())?,
            };
            Some(Located {
                location: root.label.clone(),
                place: root.place,
                file,
            })
        })
    }

    /// Labels of every root, for "looked in" messages.
    pub fn describe(&self) -> Vec<String> {
        self.roots.iter().map(|r| r.label.clone()).collect()
    }
}
