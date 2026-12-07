//! The Export screen's text fields, made with the other forms.

use gpui::{App, Entity};

use super::forms::field;
use crate::designs::input::TextInput;
use crate::state::checks;

/// A default output folder under the system temp folder.
pub(super) fn temp(name: &str) -> String {
    std::env::temp_dir()
        .join("prybar-gui-out")
        .join(name)
        .display()
        .to_string()
}

/// Where glTF files and renders go, and the bundle target.
pub(super) fn fields(cx: &mut App) -> (Entity<TextInput>, Entity<TextInput>) {
    let hint = "/path/to/bundle, bundle.gma or bundle.vpk";
    (
        field(
            cx,
            "/path/to/output",
            &temp("export"),
            false,
            checks::out_dir,
        ),
        field(cx, hint, &temp("bundle"), false, checks::out_dir),
    )
}
