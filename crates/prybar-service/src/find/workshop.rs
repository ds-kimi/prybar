use super::addons::{ends, unusable};
use super::places::{children, Place};
use super::{skip, Origin};
use crate::deps::Skipped;
use std::path::{Path, PathBuf};

/// Adds the Garry's Mod Workshop items Steam installed. A game folder
/// outside a Steam library has none, which is not an error.
pub fn workshop(game_dir: &Path, out: &mut Vec<Place>, skipped: &mut Vec<Skipped>) {
    let steamapps = game_dir.ancestors().find(|a| {
        a.file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("steamapps"))
    });
    let items = steamapps.map(|s| s.join("workshop").join("content").join("4000"));
    let Some(items) = items.filter(|i| is_folder(i, skipped)) else {
        return;
    };
    let cache = game_dir.join("cache").join("workshop");
    match children(&items) {
        Ok(found) => out.extend(found.iter().filter_map(|p| item(p, &cache, skipped))),
        Err(e) => skipped.push(skip(&items, e)),
    }
}

/// A library moved to a drive that is not there leaves a dead link.
fn is_folder(path: &Path, skipped: &mut Vec<Skipped>) -> bool {
    let found = path.is_dir();
    if !found && path.is_symlink() && !path.exists() {
        skipped.push(unusable(path));
    }
    found
}

fn item(dir: &Path, cache: &Path, skipped: &mut Vec<Skipped>) -> Option<Place> {
    let id = dir.file_name()?.to_string_lossy().into_owned();
    if !is_folder(dir, skipped) {
        return None;
    }
    let files = children(dir).map_err(|e| skipped.push(skip(dir, e)));
    let files = files.ok()?;
    // Only the game's own copy of a legacy item: it takes seconds to
    // decompress one.
    let legacy = files.iter().any(|f| ends(f, "_legacy.bin"));
    let unpacked = Some(cache.join(format!("{id}.gma"))).filter(|c| legacy && c.is_file());
    let Some(gma) = newest_gma(&files).or(unpacked) else {
        let get = format!("prybar workshop download garrysmod {id} -o <dir>");
        let why = match legacy {
            true => format!("legacy item the game has not unpacked; run `{get}`"),
            false => "no .gma in this item".to_owned(),
        };
        // Steam leaves empty folders behind.
        skipped.extend((!files.is_empty()).then(|| skip(dir, why)));
        return None;
    };
    Some(Place {
        addon: Some(id),
        ..Place::package(Origin::Workshop, gma)
    })
}

/// An old update may leave a second file behind; the newest is the
/// current version, as `workshop download` has it.
fn newest_gma(files: &[PathBuf]) -> Option<PathBuf> {
    let gmas = files.iter().filter(|f| ends(f, ".gma") && f.is_file());
    let modified = |f: &&PathBuf| f.metadata().and_then(|m| m.modified()).ok();
    gmas.max_by_key(modified).cloned()
}
