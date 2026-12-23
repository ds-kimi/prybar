//! Rules for the Import screen's fields.

use std::path::Path;

use prybar_service::import::readable;
use prybar_service::source::ModelRef;

/// Empty is fine until Import runs; anything typed must be a folder or a
/// file the import reads.
pub fn import_input(text: &str) -> Option<&'static str> {
    let text = text.trim();
    let path = Path::new(text);
    if text.is_empty() || path.is_dir() {
        return None;
    }
    if !readable(text) {
        return Some("Use a .glb, .gltf or .blend file, or a folder of them.");
    }
    (!path.is_file()).then_some("No file at this path.")
}

/// Optional; a model on disk or in a package, or a QC.
pub fn like(text: &str) -> Option<&'static str> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    if !lower.ends_with(".mdl") && !lower.ends_with(".qc") {
        return Some("Use a .mdl or a .qc file.");
    }
    let there = match ModelRef::parse(text) {
        ModelRef::Packed { package, .. } => package.is_file(),
        ModelRef::Path(_) => Path::new(text).is_file(),
    };
    (!there).then_some("No file at this path.")
}

/// Optional scale or frame rate.
pub fn above_zero(text: &str) -> Option<&'static str> {
    let text = text.trim();
    let good = |n: f32| n.is_finite() && n > 0.0;
    let bad = !text.is_empty() && !text.parse().is_ok_and(good);
    bad.then_some("Use a number above 0, or leave it empty.")
}
