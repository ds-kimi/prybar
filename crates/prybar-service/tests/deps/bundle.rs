use super::support::{opts, pack};
use super::tree;
use prybar_service::deps::{bundle, deps, BundleFormat, BundleRequest};
use prybar_service::ExitCode;
use std::path::Path;

pub fn request(src: &Path, game: &Path, out: &Path) -> BundleRequest {
    BundleRequest {
        models: vec![src.join("models/test/box.mdl").to_string_lossy().into()],
        out: out.to_path_buf(),
        deps: opts(&[game]),
        skip_game: false,
        overwrite: false,
    }
}

#[test]
fn bundle_folder_gma_and_vpk_hold_exactly_the_found_files() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, game) = (tmp.path().join("src"), tmp.path().join("game"));
    tree::tree(&src);
    tree::write(&game, "materials/models/test/wood_n.vtf", b"VTF\0");
    let req = request(&src, &game, &tmp.path().join("x"));
    let r = deps(&req.models, &req.deps).unwrap();
    let mut want: Vec<_> = r.files.into_iter().map(|d| d.path).collect();
    want.sort();
    assert!(r.missing.is_empty() && want.len() == 10, "{want:?}");
    for (name, format) in [
        ("out", BundleFormat::Folder),
        ("out.gma", BundleFormat::Gma),
        ("out.vpk", BundleFormat::Vpk),
    ] {
        let out = tmp.path().join(name);
        let b = bundle(&request(&src, &game, &out)).unwrap();
        assert_eq!(b.format, format);
        let mut got = match format {
            BundleFormat::Folder => b.files.clone(),
            _ => listed(&out),
        };
        got.sort();
        assert_eq!(got, want, "{name}");
        assert!(want
            .iter()
            .all(|p| format != BundleFormat::Folder || out.join(p).is_file()));
    }
}

#[test]
fn bundle_skips_game_content_and_refuses_to_overwrite() {
    let tmp = tempfile::tempdir().unwrap();
    let (src, game) = (tmp.path().join("src"), tmp.path().join("game"));
    tree::tree(&src);
    let stock = tmp.path().join("stock");
    tree::write(&stock, "materials/models/test/wood_n.vtf", b"VTF\0");
    pack(&stock, &game.join("pak01_dir.vpk"));
    let mut req = request(&src, &game, &tmp.path().join("out.gma"));
    req.skip_game = true;
    let b = bundle(&req).unwrap();
    assert_eq!(b.skipped.len(), 1, "{:?}", b.skipped);
    assert_eq!(b.skipped[0].path, "materials/models/test/wood_n.vtf");
    assert_eq!(b.files.len(), 9);
    let again = bundle(&req).unwrap_err();
    assert_eq!(again.exit_code(), ExitCode::Usage);
    req.overwrite = true;
    assert!(bundle(&req).is_ok());
    req.out = tmp.path().join("out.apk");
    assert_eq!(bundle(&req).unwrap_err().exit_code(), ExitCode::Usage);
}

/// Entry paths of a packed bundle, as `prybar list` prints them.
pub fn listed(package: &Path) -> Vec<String> {
    let list = prybar_service::ops::list(package, None, None).unwrap();
    list.entries.into_iter().map(|e| e.path).collect()
}
