use std::sync::atomic::AtomicBool;

use prybar_workshop::download::{download_with, DownloadOptions, ItemStatus};
use prybar_workshop::MockFetch;

use super::fixture::{install, run};
use super::nodes::{collection, item};

#[test]
fn nested_collections_download_every_item_once() {
    let tmp = tempfile::tempdir().unwrap();
    let mut fetch = MockFetch {
        // 10 holds 11 and item 1; 11 holds item 2, item 1 again and 10.
        nodes: vec![
            collection(10, &[11, 1]),
            collection(11, &[2, 1, 10]),
            item(1, "Wire / E2"),
            item(2, "Props"),
        ],
        ..Default::default()
    };
    for id in [1, 2] {
        fetch.installed.insert(id, install(tmp.path(), id));
    }
    let out = tmp.path().join("out");
    let report = run(&fetch, &[10], &out);
    assert_eq!(report.downloaded, 2);
    assert_eq!(report.failed, 0);
    assert_eq!(report.collections.len(), 2);
    assert_eq!(*fetch.downloads.lock().unwrap(), vec![1, 2]);
    let first = report.items[0].path.clone().unwrap();
    assert_eq!(first, out.join("Wire _ E2_1"));
    assert!(first.join("lua/autorun/item1.lua").is_file());
}

#[test]
fn second_run_never_overwrites_the_first() {
    let tmp = tempfile::tempdir().unwrap();
    let mut fetch = MockFetch {
        nodes: vec![item(1, "Props")],
        ..Default::default()
    };
    fetch.installed.insert(1, install(tmp.path(), 1));
    let out = tmp.path().join("out");
    let first = run(&fetch, &[1], &out);
    assert!(first.items[0].gma.is_none());
    std::fs::write(out.join("Props_1/mine.txt"), b"keep").unwrap();
    let again = run(&fetch, &[1], &out);
    assert_eq!(again.items[0].path, Some(out.join("Props_1 (2)")));
    assert!(out.join("Props_1/mine.txt").is_file());
}

#[test]
fn failures_are_reported_per_item() {
    let tmp = tempfile::tempdir().unwrap();
    let mut fetch = MockFetch {
        nodes: vec![item(1, "Good"), item(2, "Broken")],
        ..Default::default()
    };
    fetch.installed.insert(1, install(tmp.path(), 1));
    fetch.fail.insert(2, "Access denied".into());
    let report = run(&fetch, &[1, 2, 3], &tmp.path().join("out"));
    let status: Vec<_> = report.items.iter().map(|i| (i.item_id, i.status)).collect();
    assert!(status.contains(&(1, ItemStatus::Ok)));
    assert!(status.contains(&(2, ItemStatus::Failed)));
    assert!(status.contains(&(3, ItemStatus::NotFound)));
    assert_eq!(report.failed, 2);
}

#[test]
fn cancel_stops_before_the_next_item() {
    let tmp = tempfile::tempdir().unwrap();
    let mut fetch = MockFetch {
        nodes: vec![item(1, "A"), item(2, "B")],
        cancel_after: Some(1),
        ..Default::default()
    };
    fetch.installed.insert(1, install(tmp.path(), 1));
    let opts = DownloadOptions {
        app_id: 4000,
        ids: vec![1, 2],
        out: tmp.path().join("out"),
        keep_gma: false,
        force: false,
    };
    let report = download_with(&fetch, &opts, &mut |_| {}, &AtomicBool::new(false)).unwrap();
    assert!(report.cancelled);
    // Item 1 was fetched as Cancel came; whether it was extracted first
    // depends on thread timing, but it is never reported failed.
    assert_ne!(report.items[0].status, ItemStatus::Failed);
    assert_eq!(report.items[1].status, ItemStatus::Cancelled);
    assert_eq!(*fetch.downloads.lock().unwrap(), vec![1]);
}
