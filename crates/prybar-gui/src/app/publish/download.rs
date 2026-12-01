use gpui::{App, Entity};

use super::super::forms::field;
use crate::designs::input::TextInput;
use crate::state::checks;

const IDS_HINT: &str =
    "Item or collection ids, or links like steamcommunity.com/sharedfiles/filedetails/?id=123";

#[derive(Clone)]
pub struct DownloadInputs {
    /// Ids or links, separated by spaces, commas or lines.
    pub ids: Entity<TextInput>,
    pub out: Entity<TextInput>,
}

impl DownloadInputs {
    pub fn new(cx: &mut App) -> Self {
        DownloadInputs {
            ids: field(cx, IDS_HINT, "", true, checks::workshop_ids),
            out: field(
                cx,
                "/path/to/downloads",
                &downloads(),
                false,
                checks::out_dir,
            ),
        }
    }
}

/// The user's Downloads folder, where a browser would put them too.
fn downloads() -> String {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    let base = home.map_or_else(std::env::temp_dir, |h| {
        std::path::PathBuf::from(h).join("Downloads")
    });
    base.join("prybar-workshop").display().to_string()
}
