use std::sync::atomic::AtomicBool;

use prybar_workshop::download::{download_with, DownloadOptions, ItemStatus, MAX_ITEMS};
use prybar_workshop::MockFetch;

use super::fixture::{gma, run};
use super::nodes::{collection, item};

#[test]
fn legacy_lzma_bin_is_extracted() {
    let tmp = tempfile::tempdir().unwrap();
    let plain = std::fs::read(gma(tmp.path(), "old")).unwrap();
    let mut packed = Vec::new();
    lzma_rs::lzma_compress(&mut plain.as_slice(), &mut packed).unwrap();
    let bin = tmp.path().join("old_legacy.bin");
    std::fs::write(&bin, packed).unwrap();
    let mut fetch = MockFetch {
        nodes: vec![item(7, "Old")],
        ..Default::default()
    };
    fetch.installed.insert(7, bin);
    let report = run(&fetch, &[7], &tmp.path().join("out"));
    assert_eq!(
        report.items[0].status,
        ItemStatus::Ok,
        "{:?}",
        report.items[0]
    );
    let dir = report.items[0].path.clone().unwrap();
    assert!(dir.join("lua/autorun/old.lua").is_file());
}

#[test]
fn garbage_install_fails_and_leaves_no_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("content/5");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("x.gma"), b"GMAD\x03garbage").unwrap();
    let empty = tmp.path().join("content/6");
    std::fs::create_dir_all(&empty).unwrap();
    let mut fetch = MockFetch {
        nodes: vec![item(5, "Bad"), item(6, "Empty")],
        ..Default::default()
    };
    fetch.installed.insert(5, folder);
    fetch.installed.insert(6, empty);
    let out = tmp.path().join("out");
    let report = run(&fetch, &[5, 6], &out);
    assert!(report.items.iter().all(|i| i.status == ItemStatus::Failed));
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
}

#[test]
fn runaway_collection_is_refused() {
    let children: Vec<u64> = (100..100 + MAX_ITEMS as u64 + 1).collect();
    let fetch = MockFetch {
        nodes: vec![collection(1, &children)],
        ..Default::default()
    };
    let tmp = tempfile::tempdir().unwrap();
    let opts = DownloadOptions {
        app_id: 4000,
        ids: vec![1],
        out: tmp.path().join("out"),
        keep_gma: false,
        force: false,
    };
    let never = AtomicBool::new(false);
    assert!(download_with(&fetch, &opts, &mut |_| {}, &never).is_err());
    let empty = DownloadOptions {
        ids: vec![],
        ..opts
    };
    assert!(download_with(&fetch, &empty, &mut |_| {}, &never).is_err());
}
