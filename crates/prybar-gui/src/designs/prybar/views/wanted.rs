//! Which file the 3D and texture views should have loaded.

use std::path::PathBuf;

use crate::state::{AppState, Screen};
use crate::textures::Subject;

/// The model the 3D view should show, once a screen with it is open:
/// the GPU only starts for people who look at a model.
pub fn wanted(s: &AppState) -> Option<Subject> {
    if let Some(imported) = s.imported_shown() {
        return Some(imported);
    }
    let screens = [
        Screen::Inspector,
        Screen::ModelPreview,
        Screen::TexturePreview,
    ];
    screens
        .contains(&s.screen)
        .then(|| super::pick(s, super::MODEL))
        .flatten()
        .map(|d| d.path().to_owned().into())
}

/// The model or lone texture the texture screen should show, once it is
/// open: opening every game VPK is only worth it for people who look.
pub fn wanted_textures(s: &AppState) -> Option<PathBuf> {
    (s.screen == Screen::TexturePreview)
        .then(|| super::pick(s, super::TEXTURED))
        .flatten()
        .map(|d| d.path().to_owned())
}
