//! Only Windows refuses to read a file another program holds open.
#![cfg(windows)]

use prybar_vpk::{pack, PackOptions, Vpk};

const CHUNKED: PackOptions = PackOptions {
    version: 2,
    chunk_size: Some(4),
};

/// A source file another program holds open stops the pack half way. The
/// numbered archives of the previous pack must still match its dir file.
#[test]
fn a_failed_pack_keeps_the_previous_archives() {
    use std::os::windows::fs::OpenOptionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let (src, out) = (tmp.path().join("src"), tmp.path().join("p_dir.vpk"));
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("a.txt"), b"old!").unwrap();
    std::fs::write(src.join("b.txt"), b"same").unwrap();
    pack(&src, &out, &CHUNKED).unwrap();
    std::fs::write(src.join("a.txt"), b"new!").unwrap();
    let locked = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .open(src.join("b.txt"))
        .unwrap();
    assert!(pack(&src, &out, &CHUNKED).is_err());
    drop(locked);
    let vpk = Vpk::open(&out).unwrap();
    assert_eq!(vpk.read(&vpk.entries[0]).unwrap(), b"old!");
    // Only src, the dir file and its two archives: nothing half-written.
    assert_eq!(std::fs::read_dir(tmp.path()).unwrap().count(), 4);
}
