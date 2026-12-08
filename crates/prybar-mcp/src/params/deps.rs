use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DepsArgs {
    /// Models to resolve. Each item is an absolute path to a `.mdl` file, a folder, a package (`.vpk`, `.gma`, `.apk`, `.hfs`), or `<package>:<inner path>`. `*` and `?` wildcards are allowed in the file name or inner path. At most 64 items.
    pub inputs: Vec<String>,
    /// Also search sub-folders of folder or package inputs.
    #[serde(default)]
    pub recursive: bool,
    /// Name of one configured game (see games_list) to search after the model's own tree. Default: every configured game.
    pub game: Option<String>,
    /// Absolute folder searched before the model's own tree and the games, e.g. the `out` of apply_skins: previews or lists files that are not packed yet (origin `override`).
    pub with: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct BundleArgs {
    /// Models to bundle, as for model_deps. At most 64 items.
    pub inputs: Vec<String>,
    /// Absolute output. A path ending in `.gma` or `.vpk` is packed (a GMA gets a generated addon.json and only whitelisted files); any other path is a folder in game layout (`models/`, `materials/`, `sound/`).
    pub out: String,
    /// Also search sub-folders of folder or package inputs.
    #[serde(default)]
    pub recursive: bool,
    /// Name of one configured game (see games_list) to search after the model's own tree. Default: every configured game.
    pub game: Option<String>,
    /// Leave out files found in a game folder or its VPKs (stock content players already have).
    #[serde(default)]
    pub skip_game: bool,
    /// Write over an existing file, or merge into a folder that is not empty. Needs `confirm: true`: ask the user first.
    #[serde(default)]
    pub overwrite: bool,
    /// Must be true when `overwrite` is true.
    #[serde(default)]
    pub confirm: bool,
    /// Absolute folder searched first, e.g. the `out` of apply_skins: its files go into the bundle in place of the originals.
    pub with: Option<String>,
}
