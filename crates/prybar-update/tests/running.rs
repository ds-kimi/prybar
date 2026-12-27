//! `prybar self-update` while an agent keeps `prybar-mcp` open.

mod common;

use common::fixture::{signed_release, tarball, Faults};
use prybar_update::{apply, download_verified, install_plan, Kind};
use std::process::{Child, Command};

/// Not a test: the program that keeps running in the one below.
#[test]
#[ignore = "started by replaces_a_program_that_runs"]
fn keeps_running() {
    std::thread::sleep(std::time::Duration::from_secs(60));
}

fn start(exe: &std::path::Path) -> Child {
    std::fs::copy(std::env::current_exe().expect("exe"), exe).expect("copy");
    Command::new(exe)
        .args(["--ignored", "--exact", "keeps_running"])
        .spawn()
        .expect("spawn")
}

#[test]
fn replaces_a_program_that_runs() {
    let dir = tempfile::tempdir().expect("tmp");
    let exe = dir.path().join(Kind::Mcp.file_name());
    let mut child = start(&exe);
    let update = |body: &[u8]| {
        let packed = tarball(Kind::Mcp.file_name(), body);
        let (cfg, release) = signed_release(packed, Faults::default());
        let asset = release.assets[0].clone();
        let v = download_verified(&cfg, &release, &asset, &mut |_, _| {}).expect("verified");
        apply(&v, Kind::Mcp, &install_plan(&exe, "p"))
    };
    let first = update(b"new");
    let body = std::fs::read(&exe).expect("read");
    child.kill().expect("kill");
    child.wait().expect("wait");
    first.expect("applied while running");
    assert_eq!(body, b"new");
    update(b"newer").expect("applied again");
    assert_eq!(std::fs::read(&exe).expect("read"), b"newer");
    let left = std::fs::read_dir(dir.path()).expect("dir").count();
    assert_eq!(left, 1, "the copy that ran is deleted");
}
