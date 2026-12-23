use super::Tools;
use crate::report::CaseResult;
use prybar_service::package::Package;
use prybar_service::tools::config_get;
use rayon::prelude::*;
use std::path::{Path, PathBuf};

/// GMod's own content plus the mounted HL2 and CS:S packages, so the
/// sample covers several studiomdl generations.
const PACKAGES: [&str; 4] = [
    "garrysmod/garrysmod_dir.vpk",
    "sourceengine/hl2_misc_dir.vpk",
    "sourceengine/content_hl2_dir.vpk",
    "sourceengine/content_cstrike_dir.vpk",
];

pub fn run_all(root: &Path, count: usize) -> Vec<CaseResult> {
    let studiomdl = studiomdl(root);
    let gameinfo = root.join("garrysmod").join("gameinfo.txt");
    let tools = Tools {
        studiomdl: &studiomdl,
        gameinfo: &gameinfo,
    };
    let mut all = Vec::new();
    for rel in PACKAGES {
        let Ok(pkg) = Package::open(&root.join(rel)) else {
            eprintln!("skip package {rel}: not found or unreadable");
            continue;
        };
        let stems = crate::sample::sample(&pkg, count);
        let mut res: Vec<_> = stems
            .par_iter()
            .map(|s| super::run(&pkg, s, &tools))
            .collect();
        all.append(&mut res);
    }
    all
}

/// The configured game's tool: GMod for macOS and Linux ships none, so
/// there it can only come from the config. Else where Windows has it.
pub fn studiomdl(root: &Path) -> PathBuf {
    let games = config_get().map(|c| c.games).unwrap_or_default();
    let set = games
        .into_iter()
        .find(|g| g.name.eq_ignore_ascii_case("garrysmod"))
        .and_then(|g| g.studiomdl);
    set.unwrap_or_else(|| root.join("bin").join("studiomdl.exe"))
}

pub fn qc_in(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|x| x == "qc"))
}
