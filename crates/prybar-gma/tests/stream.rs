use prybar_gma::{extract_file, Error, Gma};
use prybar_io::Writer;

/// v3 addon with one entry holding `hi`; `title` is raw bytes.
fn addon(title: &[u8], path: &[u8], crc: u32) -> Vec<u8> {
    let mut w = Writer::new();
    w.put_bytes(b"GMAD").put(3u8).put(0u64).put(0u64).put(0u8);
    w.put_bytes(title).put(0u8).put_cstr("{}").put_cstr("a");
    w.put(1i32).put(1u32).put_bytes(path).put(0u8);
    w.put(2i64).put(crc).put(0u32);
    w.put_bytes(b"hi").put(0u32);
    w.into_inner()
}

/// fastgmad and gmpublisher write 0 for every CRC; `Gma::read` accepts
/// those, so extracting from disk has to as well.
#[test]
fn extracts_addons_without_crcs() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("a.gma");
    std::fs::write(&file, addon(b"n", b"lua/a.lua", 0)).unwrap();
    let out = tmp.path().join("out");
    assert_eq!(extract_file(&file, &out).unwrap().len(), 1);
    assert_eq!(std::fs::read(out.join("lua/a.lua")).unwrap(), b"hi");
}

#[test]
fn a_corrupt_entry_is_not_left_on_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("a.gma");
    std::fs::write(&file, addon(b"n", b"lua/a.lua", 1)).unwrap();
    let out = tmp.path().join("out");
    assert!(matches!(extract_file(&file, &out), Err(Error::Crc(_))));
    assert!(!out.join("lua/a.lua").exists());
}

/// Old addons carry titles and names in the author's ANSI code page.
#[test]
fn names_that_are_not_utf8_do_not_hide_the_addon() {
    let data = addon(b"caf\xe9", b"lua/\xe9.lua", crc32fast::hash(b"hi"));
    let gma = Gma::from_bytes(data).unwrap();
    assert_eq!(gma.header.name, "caf\u{e9}");
    assert_eq!(gma.entries[0].path, "lua/\u{e9}.lua");
    assert_eq!(gma.read(&gma.entries[0]).unwrap(), b"hi");
}
