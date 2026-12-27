//! Which models a batch takes, and that it takes each once.

#[path = "../../../prybar-mdl/tests/goldsrc/shared.rs"]
mod gold;
mod package;
#[path = "../deps/tree.rs"]
mod tree;

use prybar_service::deps::{deps, DepsOptions, Kind};
use prybar_service::model::{decompile, DecompileOptions};
use std::path::Path;

/// `box` with two sequence groups, and `box03`: a model of its own, whose
/// name only looks like a third.
fn grouped(root: &Path) {
    let mdl = gold::builder::build();
    let group = b"IDSQ\x0a\0\0\0";
    for (name, data) in [
        ("box", &mdl[..]),
        ("box01", group),
        ("box02", group),
        ("box03", &mdl[..]),
    ] {
        tree::write(root, &format!("models/{name}.mdl"), data);
    }
}

#[test]
fn goldsrc_sequence_groups_are_no_models_of_a_folder() {
    let tmp = tempfile::tempdir().unwrap();
    grouped(tmp.path());
    let folder = tmp.path().join("models").display().to_string();
    let opts = DecompileOptions {
        out: tmp.path().join("out"),
        ..Default::default()
    };
    let r = decompile(&[folder], &opts, &|_| {}).unwrap();
    assert!(r.failures.is_empty(), "{:?}", r.failures);
    assert_eq!(r.models.len(), 2);
}

#[test]
fn goldsrc_sequence_groups_go_with_their_model() {
    let tmp = tempfile::tempdir().unwrap();
    grouped(tmp.path());
    let opts = DepsOptions {
        game_dirs: Some(Vec::new()),
        ..Default::default()
    };
    let model = tmp.path().join("models/box.mdl").display().to_string();
    let r = deps(&[model], &opts).unwrap();
    let files = r.files.iter().map(|d| (d.kind, d.path.as_str()));
    let want = [
        (Kind::Model, "models/box.mdl"),
        (Kind::Companion, "models/box01.mdl"),
        (Kind::Companion, "models/box02.mdl"),
    ];
    assert_eq!(files.collect::<Vec<_>>(), want);
}
