//! Reading only the table of an addon on disk.

use prybar_gma::{read_entries, Error, Gma};
use prybar_io::Writer;
use std::path::PathBuf;

/// An addon of `count` one-byte files, and where its data starts.
fn addon(count: u32) -> (Vec<u8>, usize) {
    let mut w = Writer::new();
    w.put_bytes(b"GMAD").put(3u8).put(0u64).put(0u64).put(0u8);
    w.put_cstr("n").put_cstr("{}").put_cstr("a").put(1i32);
    for i in 1..=count {
        w.put(i).put_cstr(&format!("models/{i:040}.mdl"));
        w.put(1i64).put(0u32);
    }
    w.put(0u32);
    let mut data = w.into_inner();
    let start = data.len();
    data.resize(start + count as usize, b'x');
    (data, start)
}

fn file(data: &[u8]) -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("a.gma");
    std::fs::write(&path, data).unwrap();
    (tmp, path)
}

#[test]
fn a_table_longer_than_the_first_read_is_read_whole() {
    let (data, start) = addon(6000);
    assert!(start > 4 << 16, "needs several reads, is {start}");
    let (_tmp, path) = file(&data);
    let entries = read_entries(&path).unwrap();
    assert_eq!(entries, Gma::from_bytes(data).unwrap().entries);
    assert_eq!(entries.len(), 6000);
}

#[test]
fn cut_or_foreign_files_are_errors() {
    let (data, start) = addon(3);
    for cut in 0..data.len() {
        let (_tmp, path) = file(&data[..cut]);
        assert!(read_entries(&path).is_err(), "cut {cut} of {start}");
    }
    let (_tmp, path) = file(&vec![b'z'; 1 << 20]);
    assert!(matches!(read_entries(&path), Err(Error::BadMagic)));
}
