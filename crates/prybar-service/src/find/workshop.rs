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
    let Some(items) = items.filter(|i| i.is_dir()) else {
        return;
    };
    let cache = game_dir.join("cache").join("workshop");
    match children(&items) {
        Ok(found) => {
            let folders = found.into_iter().filter(|p| p.is_dir());
            out.extend(folders.filter_map(|p| item(&p, &cache, skipped)));
        }
        Err(e) => skipped.push(skip(&items, e)),
    }
}

fn item(dir: &Path, cache: &Path, skipped: &mut Vec<Skipped>) -> Option<Place> {
    let id = dir.file_name()?.to_string_lossy().into_owned();
    let files = children(dir).map_err(|e| skipped.push(skip(dir, e))).ok()?;
    let gma = newest_gma(&files).or_else(|| {
        let legacy = files.iter().find(|f| ends(f, "_legacy.bin"))?;
        // Only the game's own copy: decompressing takes seconds an item.
        let unpacked = cache.join(format!("{id}.gma"));
        if unpacked.is_file() {
            return Some(unpacked);
        }
        let get = format!("prybar workshop download garrysmod {id} -o <dir>");
        let why = format!("compressed legacy item the game has not unpacked; run `{get}`");
        skipped.push(skip(legacy, why));
        None
    })?;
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

fn ends(file: &Path, suffix: &str) -> bool {
    let name = file.file_name().map(|n| n.to_string_lossy().to_lowercase());
    name.is_some_and(|n| n.ends_with(suffix))
}
