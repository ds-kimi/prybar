//! Skins on the Textures screen: family tabs over a slot grid, a work
//! folder of PNGs edited in any app and shown live in 2D and 3D, then
//! built into VTF and VMT files and packed. Every step is the service's
//! `skin` call the CLI and MCP make too.

mod bar;
mod build;
mod decode;
mod extract;
mod grid;
mod levels;
mod live;
mod opener;
mod slot_ops;
mod sync;
#[cfg(test)]
mod tests;
mod work;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{RenderImage, Task};
use prybar_service::skin::{FileStatus, Manifest, Watch, WorkTexture};
use prybar_vtf::Image;

pub use bar::{actions, build_panel};
pub use build::BuildForm;
pub use decode::work as decode_work;
pub use grid::grid;
pub use sync::dock;

use super::TextureSet;

/// The work folder once extracted: its manifest and what was last seen
/// of each PNG.
pub struct Work {
    pub dir: PathBuf,
    pub man: Manifest,
    watch: Watch,
}

#[derive(Default)]
pub struct Skins {
    /// The skin family the grid shows, kept equal to the 3D view's skin.
    pub family: usize,
    /// Draw the UV wireframe over the 2D preview.
    pub uv: bool,
    /// Show an edited slot as the game will: encoded like the original.
    pub compressed: bool,
    pub work: Option<Work>,
    /// Changed work files (by `skin.json` name) and their problems.
    pub changed: HashMap<String, FileStatus>,
    /// Material slots whose picture comes from the work folder: GPU
    /// levels (kept to send again when the 3D view reloads) and thumbnail.
    pub live: HashMap<usize, (Arc<Vec<Image>>, Arc<RenderImage>)>,
    /// Stock thumbnails per material slot.
    pub thumbs: HashMap<usize, Arc<RenderImage>>,
    /// UI-thread time of the last live update, for the frame budget.
    pub last_update_ms: f32,
    /// What is running ("Extracting textures"), shown in the action row.
    pub busy: Option<&'static str>,
    /// The last action's outcome; `true` marks an error.
    pub note: Option<(String, bool)>,
    pub build: Option<BuildForm>,
    /// Where work folders go; `None` uses the config folder. Tests point
    /// it at a temporary one.
    pub home: Option<PathBuf>,
    pub(crate) poll: Option<Task<()>>,
    /// Work running; one started later must not cancel an earlier one.
    pub(crate) tasks: Vec<Task<()>>,
    /// Edits asked for while the work folder is still being extracted.
    pub(crate) waiting: Vec<work::Then>,
}

impl Skins {
    /// The work PNG painted for `material`'s base texture, once extracted.
    pub fn file_of(&self, set: &TextureSet, material: usize) -> Option<&WorkTexture> {
        let name = &set.skins.materials.get(material)?.name;
        let man = &self.work.as_ref()?.man;
        man.textures
            .iter()
            .find(|t| (t.uses.iter()).any(|u| &u.material == name && u.param == "$basetexture"))
    }

    /// Material slots that draw the work file `file`.
    pub fn users_of(&self, set: &TextureSet, file: &str) -> Vec<usize> {
        let Some(t) =
            (self.work.as_ref()).and_then(|w| w.man.textures.iter().find(|t| t.file == file))
        else {
            return Vec::new();
        };
        let named = |m: &&prybar_service::skin::SkinMaterial| {
            (t.uses.iter()).any(|u| u.material == m.name && u.param == "$basetexture")
        };
        set.skins
            .materials
            .iter()
            .filter(named)
            .map(|m| m.index)
            .collect()
    }
}

/// One work folder per model, under the app's config folder, so edits
/// survive a restart and opening the model again finds them.
pub fn default_dir(home: Option<&Path>, model: &Path) -> Option<PathBuf> {
    let home = match home {
        Some(h) => h.to_owned(),
        None => prybar_tools::config::config_path()
            .ok()?
            .parent()?
            .join("skins"),
    };
    let stem = model.file_stem()?.to_string_lossy().into_owned();
    let key = model.to_string_lossy();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in key.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    Some(home.join(format!("{stem}-{h:016x}")))
}

/// id prefix, tooltip. The first match wins.
const TIPS: [(&str, &str); 12] = [
    (
        "pb-skin-tab",
        "Show this skin family here and in the 3D view",
    ),
    (
        "pb-skin-slot",
        "Show this material; drop a picture on it to replace its texture",
    ),
    (
        "pb-skin-edit",
        "Open the texture as PNG in your image editor; every save shows here live (E)",
    ),
    (
        "pb-skin-replace",
        "Use another picture (PNG, TGA, JPEG, BMP or VTF) for this texture",
    ),
    (
        "pb-skin-revert",
        "Put the original texture back, dropping every edit to it",
    ),
    (
        "pb-skin-build-to",
        "Choose a folder and write materials/... into it",
    ),
    (
        "pb-skin-build",
        "Build the edited textures into VTF and VMT files, then pack them",
    ),
    (
        "pb-skin-uv",
        "Draw the UV wireframe of this material over the texture (U)",
    ),
    (
        "pb-skin-compressed",
        "Show an edited texture as the game will get it, encoded like the original (C)",
    ),
    (
        "pb-skin-mode-replace",
        "Keep the game's paths: the folder overrides the stock textures as an addon",
    ),
    (
        "pb-skin-mode-variant",
        "New file names beside the originals, which stay untouched",
    ),
    (
        "pb-skin-pack",
        "Pack the built folder into a .gma (addon.json added when missing) or .vpk",
    ),
];

/// What each skins control does, for its tooltip.
pub fn tip(id: &str) -> &'static str {
    let hit = TIPS
        .iter()
        .find(|(p, _)| id == *p || id.starts_with(&format!("{p}-")));
    hit.map_or("Change the model's skin", |(_, tip)| tip)
}
