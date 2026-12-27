use std::collections::HashSet;

use prybar_workshop::download::ItemStatus;
use prybar_workshop::MockFetch;

use super::fixture::{install, run};
use super::nodes::item;

/// The app and an agent may fetch the same item at the same time: each
/// run gets a folder of its own.
#[test]
fn runs_at_the_same_time_never_share_a_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = install(tmp.path(), 1);
    let out = tmp.path().join("out");
    let one = || {
        let mut fetch = MockFetch {
            nodes: vec![item(1, "A")],
            ..Default::default()
        };
        fetch.installed.insert(1, folder.clone());
        run(&fetch, &[1], &out).items.remove(0)
    };
    let all: Vec<_> = std::thread::scope(|s| {
        let runs: Vec<_> = (0..16).map(|_| s.spawn(one)).collect();
        runs.into_iter().map(|r| r.join().unwrap()).collect()
    });
    assert!(all.iter().all(|i| i.status == ItemStatus::Ok), "{all:?}");
    let paths: HashSet<_> = all.iter().map(|i| i.path.clone()).collect();
    assert_eq!(paths.len(), 16);
}
