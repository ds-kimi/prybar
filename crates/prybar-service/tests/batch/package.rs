use super::tree;
use prybar_service::model::{decompile, DecompileOptions};
use prybar_service::ops::{pack, PackRequest};
use std::path::Path;

/// `<dir>/<name>` with one model in it.
fn addon(dir: &Path, name: &str) -> String {
    let (src, out) = (dir.join("src"), dir.join(name));
    tree::write(&src, "models/box.mdl", &tree::model(None));
    let req = PackRequest {
        src,
        out: out.clone(),
        vpk_version: 2,
        chunk_size: None,
    };
    pack(&req).unwrap();
    out.display().to_string()
}

#[test]
fn one_package_named_in_two_ways_is_decompiled_once() {
    let tmp = tempfile::tempdir().unwrap();
    let addon = addon(tmp.path(), "weapons_357.vpk");
    let again = format!("{}/./weapons_357.vpk", tmp.path().display());
    let opts = DecompileOptions {
        out: tmp.path().join("out"),
        ..Default::default()
    };
    // Its number does not make it one of the data archives of a VPK.
    let r = decompile(&[addon, again], &opts, &|_| {}).unwrap();
    assert_eq!((r.models.len(), r.warnings.len()), (1, 1), "{r:#?}");
}
