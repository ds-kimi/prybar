//! Where textures are searched, in engine order.

use crate::package::Package;
use crate::source::ModelRef;
use serde::Serialize;
use std::path::PathBuf;
use std::sync::Arc;

mod over;
mod read;

#[derive(Clone)]
enum Src {
    Folder(PathBuf),
    /// Shared: every model tree of a batch searches the same game VPKs,
    /// which are costly to open.
    Package(Arc<Package>),
}

#[derive(Clone)]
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
    /// The `--with` folder searched before everything else, to preview
    /// textures that are not packed yet.
    Override,
}

/// Ordered search roots; each is a game-style tree holding `materials/`.
#[derive(Clone)]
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
    /// then every configured game folder and its VPKs.
    pub fn for_model(arg: &str, game_dirs: &[PathBuf]) -> Sources {
        Sources::with_model(arg, &Sources::games(game_dirs))
    }

    /// Every game folder and its VPKs, opened once to be shared by
    /// `with_model`. Packages that fail to open are skipped: one broken
    /// VPK should not hide the others.
    pub fn games(game_dirs: &[PathBuf]) -> Sources {
        let mut roots = Vec::new();
        for dir in game_dirs {
            roots.push(root(Src::Folder(dir.clone()), Place::GameFolder));
            roots.extend(
                super::roots::game_vpks(dir)
                    .filter_map(|p| Package::open(&p).ok())
                    .map(|p| root(Src::Package(Arc::new(p)), Place::GameVpk)),
            );
        }
        Sources { roots }
    }

    /// The model's own tree, searched before the roots of `games`.
    pub fn with_model(arg: &str, games: &Sources) -> Sources {
        let own = match ModelRef::parse(arg) {
            ModelRef::Path(p) => {
                super::roots::tree_root(&p).map(|d| root(Src::Folder(d), Place::Loose))
            }
            ModelRef::Packed { package, .. } => Package::open(&package)
                .ok()
                .map(|p| root(Src::Package(Arc::new(p)), Place::Package)),
        };
        let roots = own.into_iter().chain(games.roots.iter().cloned()).collect();
        Sources { roots }
    }
}

fn root(src: Src, place: Place) -> Root {
    let label = match &src {
        Src::Folder(d) => d.display().to_string(),
        Src::Package(p) => p.path().display().to_string(),
    };
    Root { src, place, label }
}
