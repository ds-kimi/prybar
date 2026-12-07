use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListSkinsArgs {
    /// One model: an absolute path to a `.mdl` file, or `<absolute package path>:<inner path>`. Materials are searched in the model's own tree or package, then in the configured games.
    pub model: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExtractSkinsArgs {
    /// One model, as for list_skins.
    pub model: String,
    /// Absolute work folder to fill (created). It gets one PNG per texture, grouped by skin family, a `_uv.png` template per material and `skin.json`.
    pub out: String,
    /// Also extract bump maps and masks, not only base textures.
    #[serde(default)]
    pub all_maps: bool,
    /// Replace PNGs already in the work folder: edits there are lost. Needs `confirm: true`.
    #[serde(default)]
    pub overwrite: bool,
    /// Must be true when `overwrite` is true.
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SkinStatusArgs {
    /// Absolute work folder made by extract_skins.
    pub dir: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ApplySkinsArgs {
    /// Absolute work folder made by extract_skins.
    pub dir: String,
    /// Absolute addon-layout folder to write (`materials/...` inside). Never a package.
    pub out: String,
    /// `replace` (default): original material paths, the folder overrides the stock files when mounted as an addon. `variant`: new `<material>_<suffix>` files, originals untouched, with QC lines for a new skin family.
    pub mode: Option<String>,
    /// Variant name suffix: `a-z`, `0-9`, `_`, 1 to 32 characters. Default `custom`.
    pub suffix: Option<String>,
    /// Write over files in `out` that apply_skins did not make. Needs `confirm: true`: ask the user first.
    #[serde(default)]
    pub force: bool,
    /// Must be true when `force` is true.
    #[serde(default)]
    pub confirm: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct EditSkinFileArgs {
    /// Absolute work folder made by extract_skins.
    pub dir: String,
    /// Work file as listed by extract_skins `files` (`skin0/body.png`). Templates (`_uv.png`) and other files are refused.
    pub file: String,
    /// `replace`: write `image` in place of the work file. `revert`: write the extracted original again, undoing every edit.
    pub action: String,
    /// For `replace`: absolute path of the picture to use (png, tga, jpg, bmp or vtf).
    pub image: Option<String>,
    /// Must be true: the work file's current pixels are lost. Ask the user first when they painted it.
    #[serde(default)]
    pub confirm: bool,
}
