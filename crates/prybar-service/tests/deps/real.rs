//! Opt-in pass over a real Garry's Mod install:
//! `PRYBAR_E2E_GAME_DIR=<.../garrysmod> cargo test -p prybar-service --test deps -- --ignored --nocapture`.
//! Prints the counts for the log and checks that a GMA bundle lists back
//! exactly the files the dependency list found.

use prybar_service::deps::{bundle, deps, BundleRequest, DepOrigin, DepsOptions};
use prybar_service::package::Package;
use std::path::{Path, PathBuf};

const MODELS: [&str; 3] = [
    "models/props_c17/oildrum001.mdl",
    "models/alyx.mdl",
    "models/player/kleiner.mdl",
];

/// `pak:models/...` for the first game VPK holding `model`.
fn packed(game: &Path, model: &str) -> Option<String> {
    let dirs = [game.to_path_buf(), game.parent()?.join("sourceengine")];
    let vpks = dirs
        .iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flat_map(|rd| rd.filter_map(|e| e.ok().map(|e| e.path())));
    vpks.filter(|p| p.to_string_lossy().ends_with("_dir.vpk"))
        .find(|p| Package::open(p).is_ok_and(|pkg| pkg.contains(model)))
        .map(|p| format!("{}:{model}", p.display()))
}

#[test]
#[ignore = "needs PRYBAR_E2E_GAME_DIR"]
fn real_models_list_and_bundle() {
    let Some(game) = std::env::var_os("PRYBAR_E2E_GAME_DIR").map(PathBuf::from) else {
        return;
    };
    let opts = DepsOptions {
        recursive: false,
        game_dirs: Some(vec![game.clone()]),
        with: None,
    };
    let tmp = tempfile::tempdir().unwrap();
    for model in MODELS {
        let arg = packed(&game, model).unwrap_or_else(|| panic!("{model} not in any VPK"));
        let out = tmp.path().join(format!("{}.gma", model.replace('/', "_")));
        check(&arg, &opts, &out);
    }
}

/// Lists `arg`, bundles it into `out` and lists the bundle back.
fn check(arg: &str, opts: &DepsOptions, out: &Path) {
    let r = deps(&[arg.to_owned()], opts).unwrap();
    let scripts = r.files.iter().filter(|d| d.origin == DepOrigin::NotAFile);
    let (files, missing) = (r.files.len(), &r.missing);
    eprintln!(
        "{arg}: {files} files, {} sound scripts, missing {missing:?}",
        scripts.count()
    );
    let req = BundleRequest {
        models: vec![arg.to_owned()],
        out: out.to_path_buf(),
        deps: opts.clone(),
        skip_game: false,
        overwrite: false,
    };
    let b = bundle(&req).unwrap();
    let mut listed = super::bundle::listed(out);
    let skipped = |p: &String| b.skipped.iter().any(|s| &s.path == p);
    let found = r.files.iter().filter(|d| d.file.is_some());
    let mut want: Vec<String> = found
        .map(|d| d.path.clone())
        .filter(|p| !skipped(p))
        .collect();
    listed.sort();
    want.sort();
    assert_eq!(listed, want, "{arg}");
    eprintln!("  bundled {} files, skipped {:?}", b.files.len(), b.skipped);
}
