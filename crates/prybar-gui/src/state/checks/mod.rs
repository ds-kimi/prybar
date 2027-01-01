//! Rules for form text, with messages that say what to type instead.

mod import;
mod paths;
mod publish;

pub use import::{above_zero, import_input, like};
pub use paths::{existing, game_dir, item_id, preview};
pub use publish::{description, tags, title};

use std::path::Path;

/// Decompile output: the folder is created, so it only has to be a full path.
pub fn out_dir(text: &str) -> Option<&'static str> {
    if text.trim().is_empty() {
        return Some("Choose an output folder.");
    }
    (!Path::new(text.trim()).is_absolute()).then_some("Use a full path, like /tmp/prybar-out.")
}

/// Empty is fine until Download is pressed; anything typed must parse.
pub fn workshop_ids(text: &str) -> Option<&'static str> {
    let given = !text.trim().is_empty();
    let bad = prybar_service::workshop::parse_ids(&[text.to_owned()]).is_err();
    (given && bad).then_some("Use Workshop ids or links, separated by spaces, commas or lines.")
}

/// Empty is fine until compile runs; anything typed must be a real QC
/// or a folder of them.
pub fn qc(text: &str) -> Option<&'static str> {
    let text = text.trim();
    if text.is_empty() || Path::new(text).is_dir() {
        return None;
    }
    if !text.to_ascii_lowercase().ends_with(".qc") {
        return Some("A QC file name ends in .qc.");
    }
    (!Path::new(text).is_file()).then_some("No file at this path.")
}
