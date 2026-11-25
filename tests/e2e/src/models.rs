//! The real models the end-to-end tests cover, relative to the GMod
//! `garrysmod` folder named by `PRYBAR_E2E_GAME_DIR`. Each one stands
//! for a case the writer must get right.

use std::path::Path;

/// `(package, model inside it)`, a hard case each.
pub const MODELS: [(&str, &str); 10] = [
    ("fallbacks_dir.vpk", "models/fleshgibs.mdl"),
    ("garrysmod_dir.vpk", "models/dog.mdl"),
    (
        "../sourceengine/content_hl2_dir.vpk",
        "models/props_hive/websackhalf_c.mdl",
    ),
    (
        "../sourceengine/content_hl2_dir.vpk",
        "models/advisorbarn/dsa3.mdl",
    ),
    (
        "../sourceengine/hl2_misc_dir.vpk",
        "models/props_c17/oildrum001.mdl",
    ),
    (
        "../sourceengine/content_hl2_dir.vpk",
        "models/combine_strider_vsdog.mdl",
    ),
    (
        "../sourceengine/hl2_misc_dir.vpk",
        "models/zombie/classic.mdl",
    ),
    ("../sourceengine/content_hl2_dir.vpk", "models/alyx_ep2.mdl"),
    ("garrysmod_dir.vpk", "models/player/kleiner.mdl"),
    ("garrysmod_dir.vpk", "models/antlion.mdl"),
];

/// `package:model` refs whose package exists under `game`.
pub fn refs(game: &Path) -> Vec<String> {
    MODELS
        .iter()
        .map(|(pkg, mdl)| (game.join(pkg), mdl))
        .filter(|(pkg, _)| pkg.is_file())
        .map(|(pkg, mdl)| format!("{}:{mdl}", pkg.display()))
        .collect()
}
