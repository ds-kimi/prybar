//! The skin flow on real game models, run by hand: `PRYBAR_GAME_DIR`
//! (searched for materials), `PRYBAR_SKIN_MODELS` (comma-separated
//! model arguments) and `PRYBAR_EVIDENCE` (output folder, local only).

use super::compare::{before_after, overrides, tint};
use prybar_service::skin::{apply, extract, ApplyOptions, ExtractOptions, SkinOptions};
use std::path::{Path, PathBuf};

#[test]
#[ignore = "needs a local game; see the module docs"]
fn reskin_real_models() {
    let var = |k: &str| std::env::var(k).unwrap_or_else(|_| panic!("{k}"));
    let game = PathBuf::from(var("PRYBAR_GAME_DIR"));
    let evidence = PathBuf::from(var("PRYBAR_EVIDENCE"));
    for (i, arg) in var("PRYBAR_SKIN_MODELS").split(',').enumerate() {
        let dir = evidence.join(format!("model{i}"));
        let _ = std::fs::remove_dir_all(&dir);
        one(arg, &game, &dir);
    }
}

/// Extract, tint the largest texture, apply, render before and after in
/// the family that shows it, and list the built files through deps.
fn one(arg: &str, game: &Path, dir: &Path) {
    let source = SkinOptions {
        game_dirs: Some(vec![game.to_owned()]),
    };
    let work = dir.join("work");
    let o = ExtractOptions {
        source,
        ..Default::default()
    };
    let r = extract(arg, &work, &o).unwrap();
    let pick = (r.files.iter()).max_by_key(|f| f.width * f.height);
    let pick = pick.expect("no texture");
    let rel = pick.file.strip_prefix(&work).unwrap().to_string_lossy();
    let rel = rel.replace('\\', "/");
    let family = r.families.iter().position(|f| f.files.contains(&rel));
    let family = family.unwrap();
    tint(&pick.file);
    let out = dir.join("built");
    let built = apply(&work, &out, &ApplyOptions::default()).unwrap();
    let built: Vec<_> = built.built.iter().map(|b| &b.path).collect();
    let changed = before_after(arg, family, &out, dir);
    let over = overrides(arg, game, out);
    let (fams, files, notes) = (r.families.len(), r.files.len(), &r.notes);
    let tinted = &pick.vtf;
    println!("{arg}: families {fams} files {files} tinted {tinted} (family {family}) built {built:?} changed px {changed} override {over:?} notes {notes:?}");
    assert!(changed > 0 && over.contains(tinted));
}
