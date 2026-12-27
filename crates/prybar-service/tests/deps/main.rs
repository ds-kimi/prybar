//! Dependency lists and bundles over synthetic trees: loose, packed,
//! game roots, include chains, cycles and case mismatches. `real.rs`
//! checks real models when `PRYBAR_E2E_GAME_DIR` is set.

mod bundle;
mod include;
mod over;
mod over_tree;
mod real;
mod stock;
mod support;
mod tree;
mod trees;

use prybar_service::deps::{deps, DepOrigin, Kind};
use support::{dep, opts, pack, run};

#[test]
fn loose_tree_with_includes_patches_and_case() {
    let tmp = tempfile::tempdir().unwrap();
    tree::tree(tmp.path());
    let r = run(&tmp.path().join("models/test/box.mdl"), &[]).unwrap();
    assert_eq!(r.models, ["models/test/box.mdl"]);
    let model = dep(&r, "models/test/box.mdl");
    assert_eq!((model.kind, model.origin), (Kind::Model, DepOrigin::Loose));
    assert_eq!(model.required_by, ["models/test/inc.mdl"]);
    assert_eq!(dep(&r, "models/test/box.vvd").kind, Kind::Companion);
    let inc = dep(&r, "models/test/inc.mdl");
    assert_eq!(
        (inc.kind, inc.origin),
        (Kind::IncludedModel, DepOrigin::Loose)
    );
    let vmt = &dep(&r, "materials/models/test/box.vmt").required_by;
    assert_eq!(vmt, &["models/test/box.mdl", "models/test/inc.mdl"]);
    let base = &dep(&r, "materials/models/test/base.vmt").required_by;
    assert_eq!(base, &["materials/models/test/box.vmt"]);
    let wood = dep(&r, "materials/models/test/wood.vtf");
    assert_eq!(wood.origin, DepOrigin::Loose);
    assert_eq!(r.missing, ["materials/models/test/wood_n.vtf"]);
    let runtime = |p: &str| p.contains("cubemap") || p.contains("_rt_");
    assert!(!r.files.iter().any(|d| runtime(&d.path)));
    assert_eq!(r.files.len(), 10, "{:#?}", r.files);
    assert!(r.failures.is_empty() && r.notes.is_empty(), "{r:#?}");
}

#[test]
fn packed_model_with_game_folder_and_game_vpk() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, game) = (tmp.path().join("src"), tmp.path().join("game"));
    tree::tree(&src);
    let addon = tmp.path().join("addon.vpk");
    pack(&src, &addon);
    let stock = tmp.path().join("stock");
    tree::write(&stock, "materials/models/test/wood_n.vtf", b"VTF\0");
    pack(&stock, &game.join("pak01_dir.vpk"));
    let arg = format!("{}:models/test/box.mdl", addon.display());
    let r = deps(&[arg], &opts(&[&game])).unwrap();
    for p in ["models/test/box.mdl", "models/test/box.vvd"] {
        assert_eq!(dep(&r, p).origin, DepOrigin::Package, "{p}");
    }
    let vmt = dep(&r, "materials/models/test/box.vmt");
    assert_eq!(vmt.origin, DepOrigin::Package);
    let stock = dep(&r, "materials/models/test/wood_n.vtf");
    assert_eq!(stock.origin, DepOrigin::GameVpk);
    assert!(stock.found_in.as_ref().unwrap().ends_with("pak01_dir.vpk"));
    assert!(r.missing.is_empty(), "{:?}", r.missing);
    assert_eq!(r.searched.len(), 3, "{:?}", r.searched);
    // A bare package is the whole addon, at any depth, without `-r`.
    let whole = deps(&[addon.display().to_string()], &opts(&[&game])).unwrap();
    assert_eq!(whole.models, ["models/test/box.mdl", "models/test/inc.mdl"]);
}

#[test]
fn missing_companions_and_material() {
    let tmp = tempfile::tempdir().unwrap();
    let mdl = tmp.path().join("models/test/box.mdl");
    tree::write(tmp.path(), "models/test/box.mdl", &tree::model(None));
    let mut missing = run(&mdl, &[]).unwrap().missing;
    missing.sort();
    let want = [
        "materials/models/test/box.vmt",
        "models/test/box.dx90.vtx",
        "models/test/box.vvd",
    ];
    assert_eq!(missing, want);
}

#[test]
fn vmt_cycles_and_unreadable_models() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    tree::write(root, "models/test/box.mdl", &tree::model(None));
    tree::write(
        root,
        "materials/models/test/box.vmt",
        b"patch { include models/test/a }",
    );
    tree::write(
        root,
        "materials/models/test/a.vmt",
        b"patch { include models/test/box }",
    );
    let r = run(&root.join("models/test/box.mdl"), &[]).unwrap();
    assert_eq!(
        dep(&r, "materials/models/test/a.vmt").origin,
        DepOrigin::Loose
    );
    assert!(
        r.notes.iter().any(|n| n.contains("cyclic")),
        "{:?}",
        r.notes
    );
    tree::write(root, "models/test/bad.mdl", b"IDST\x31\0\0\0");
    assert!(run(&root.join("models/test/bad.mdl"), &[]).is_err());
    let r = run(&root.join("models/test"), &[]).unwrap();
    assert_eq!((r.models.len(), r.failures.len()), (1, 1), "{r:#?}");
}
