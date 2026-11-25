use super::support::opts;
use super::tree;
use prybar_service::deps::{deps, DepOrigin};

/// Two addon trees under one folder: each model's materials come from
/// its own tree, and a file one tree lacks but another holds is found.
#[test]
fn every_tree_in_a_folder_searches_its_own_materials() {
    let tmp = tempfile::tempdir().unwrap();
    let (a, b) = (tmp.path().join("a"), tmp.path().join("b"));
    tree::write(&a, "models/test/box.mdl", &tree::model(None));
    tree::tree(&b);
    std::fs::rename(
        b.join("models/test/box.mdl"),
        b.join("models/test/other.mdl"),
    )
    .unwrap();
    let all = [&a, &b].map(|t| t.to_string_lossy().into_owned());
    let mut o = opts(&[]);
    o.recursive = true;
    let r = deps(&all, &o).unwrap();
    let want = ["box", "inc", "other"].map(|m| format!("models/test/{m}.mdl"));
    assert_eq!(r.models, want);
    let vmt = r
        .files
        .iter()
        .find(|d| d.path == "materials/models/test/box.vmt")
        .unwrap();
    assert_eq!(vmt.origin, DepOrigin::Loose);
    assert!(vmt.found_in.as_ref().unwrap().ends_with("b"), "{vmt:?}");
    assert!(
        r.missing.iter().all(|m| !m.ends_with(".vmt")),
        "{:?}",
        r.missing
    );
    assert_eq!(r.searched.len(), 2, "{:?}", r.searched);
}

/// Several inputs and none readable: an error, never an empty bundle.
#[test]
fn no_readable_model_is_an_error() {
    let none = ["nothing/", "gone.vpk:models/x.mdl"].map(String::from);
    assert!(deps(&none, &opts(&[])).is_err());
}
