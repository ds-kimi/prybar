use std::sync::atomic::AtomicBool;

use prybar_workshop::download::{download_with, DownloadOptions, ItemStatus};
use prybar_workshop::MockFetch;

use super::fixture::install;
use super::nodes::{collection, item};

fn opts(ids: &[u64], out: std::path::PathBuf, keep_gma: bool) -> DownloadOptions {
    DownloadOptions {
        app_id: 4000,
        ids: ids.to_vec(),
        out,
        keep_gma,
        force: false,
    }
}

/// A chain deeper than the walk goes fails loudly instead of dropping
/// the items at the bottom.
#[test]
fn too_deep_a_chain_is_an_error() {
    let mut nodes: Vec<_> = (1..=12).map(|id| collection(id, &[id + 1])).collect();
    nodes.push(item(13, "Bottom"));
    let fetch = MockFetch {
        nodes,
        ..Default::default()
    };
    let tmp = tempfile::tempdir().unwrap();
    let never = AtomicBool::new(false);
    let run = download_with(
        &fetch,
        &opts(&[1], tmp.path().join("o"), false),
        &mut |_| {},
        &never,
    );
    assert!(run.unwrap_err().to_string().contains("levels deep"));
}

/// The kept `.gma` is a straight copy of Steam's file.
#[test]
fn kept_gma_is_a_copy_of_the_install() {
    let tmp = tempfile::tempdir().unwrap();
    let mut fetch = MockFetch {
        nodes: vec![item(1, "A")],
        ..Default::default()
    };
    let folder = install(tmp.path(), 1);
    fetch.installed.insert(1, folder.clone());
    let never = AtomicBool::new(false);
    let o = opts(&[1], tmp.path().join("o"), true);
    let report = download_with(&fetch, &o, &mut |_| {}, &never).unwrap();
    assert_eq!(report.items[0].status, ItemStatus::Ok);
    let kept = std::fs::read(report.items[0].gma.as_ref().unwrap()).unwrap();
    assert_eq!(kept, std::fs::read(folder.join("addon.gma")).unwrap());
}

/// A corrupt entry fails the item and removes its half-written folder.
#[test]
fn a_failed_item_leaves_nothing_behind() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = install(tmp.path(), 1);
    let gma = folder.join("addon.gma");
    let mut bytes = std::fs::read(&gma).unwrap();
    let at = bytes.len() - 6;
    bytes[at] ^= 0xff;
    std::fs::write(&gma, bytes).unwrap();
    let mut fetch = MockFetch {
        nodes: vec![item(1, "A")],
        ..Default::default()
    };
    fetch.installed.insert(1, folder);
    let out = tmp.path().join("o");
    let never = AtomicBool::new(false);
    let report =
        download_with(&fetch, &opts(&[1], out.clone(), true), &mut |_| {}, &never).unwrap();
    assert_eq!(
        report.items[0].status,
        ItemStatus::Failed,
        "{:?}",
        report.items[0]
    );
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
}
