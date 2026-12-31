use super::places::{children, Place};
use super::{skip, Origin, GONE};
use crate::deps::Skipped;
use crate::package::Format;
use crate::source::is_data_archive;
use std::path::{Path, PathBuf};

/// Adds each folder and package of an `addons/` folder.
pub fn addons(dir: &Path, out: &mut Vec<Place>, skipped: &mut Vec<Skipped>) {
    match children(dir) {
        Ok(found) => out.extend(found.into_iter().filter_map(|p| addon(p, skipped))),
        Err(e) => skipped.push(skip(dir, e)),
    }
}

fn addon(path: PathBuf, skipped: &mut Vec<Skipped>) -> Option<Place> {
    let name = path.file_name()?.to_string_lossy().into_owned();
    // `is_dir` and `is_file` see through links: developers link their
    // work folder here, and only the link's own path means anything.
    if path.is_dir() {
        return (!name.starts_with('.')).then(|| Place {
            origin: Origin::AddonFolder,
            addon: Some(name),
            trees: Some(vec![path.clone()]),
            container: path,
        });
    }
    if !path.is_file() {
        skipped.push(unusable(&path));
        return None;
    }
    let origin = match Format::from_path(&path)? {
        Format::Gma => Origin::AddonGma,
        Format::Vpk if !is_data_archive(&path) => Origin::AddonVpk,
        _ => return None,
    };
    Some(Place::package(origin, path))
}

/// Why something that is neither a file nor a folder was left out. A link
/// may lead somewhere real and still be refused: Windows does not follow
/// a junction it does not trust, in an SSH session for one.
pub fn unusable(path: &Path) -> Skipped {
    match path.metadata() {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => skip(path, GONE),
        Err(e) => skip(path, format!("cannot be opened: {e}")),
        Ok(_) => skip(path, "not a file or a folder"),
    }
}

/// Whether a file name ends with `suffix`, which is lower case.
pub fn ends(file: &Path, suffix: &str) -> bool {
    let name = file.file_name().map(|n| n.to_string_lossy().to_lowercase());
    name.is_some_and(|n| n.ends_with(suffix))
}
