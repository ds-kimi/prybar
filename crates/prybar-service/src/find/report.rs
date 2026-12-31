use crate::deps::Skipped;
use serde::Serialize;
use std::collections::BTreeMap;

/// The kind of place a file was found in, in the order hits are listed.
/// Not the order the game loads them: that is not known here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    GameFolder,
    GameVpk,
    AddonFolder,
    AddonGma,
    AddonVpk,
    /// A Workshop item, or the game's unpacked copy of a legacy one.
    Workshop,
}

impl Origin {
    pub const ALL: [Self; 6] = [
        Self::GameFolder,
        Self::GameVpk,
        Self::AddonFolder,
        Self::AddonGma,
        Self::AddonVpk,
        Self::Workshop,
    ];

    /// The name JSON output uses.
    pub fn name(self) -> &'static str {
        match self {
            Self::GameFolder => "game_folder",
            Self::GameVpk => "game_vpk",
            Self::AddonFolder => "addon_folder",
            Self::AddonGma => "addon_gma",
            Self::AddonVpk => "addon_vpk",
            Self::Workshop => "workshop",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hit {
    /// The file, or `<package>:<path>`, as model commands take it.
    #[serde(rename = "ref")]
    pub reference: String,
    /// Path inside the game, addon or package, with `/`.
    pub path: String,
    pub size: u64,
    pub origin: Origin,
    /// Folder or package on disk that holds the file.
    pub container: String,
    /// Addon folder name or Workshop id, when there is one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub addon: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FindReport {
    pub game: String,
    pub query: String,
    /// Every match, before `limit`.
    pub total: usize,
    /// `hits` was cut at `limit`.
    pub truncated: bool,
    pub hits: Vec<Hit>,
    /// Places read, per origin.
    pub searched: BTreeMap<Origin, usize>,
    /// What could not be read, so may hide matches.
    pub skipped: Vec<Skipped>,
}
