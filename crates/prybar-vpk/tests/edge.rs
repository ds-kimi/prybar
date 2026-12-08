//! Cases real archives hit that the format notes do not cover.

use prybar_io::Writer;
use prybar_vpk::{pack, Error, PackOptions, Vpk};

/// v1 dir file with one entry `d/<name>.txt` holding `hi`.
fn one(name: &[u8], archive: u16) -> Vec<u8> {
    let mut t = Writer::new();
    t.put_cstr("txt").put_cstr("d").put_bytes(name).put(0u8);
    t.put(crc32fast::hash(b"hi")).put(0u16).put(archive);
    t.put(0u32).put(2u32).put(0xffffu16);
    t.put(0u8).put(0u8).put(0u8);
    let t = t.into_inner();
    let mut w = Writer::new();
    w.put(0x55aa_1234u32).put(1u32).put(t.len() as u32);
    w.put_bytes(&t).put_bytes(b"hi");
    w.into_inner()
}

#[test]
fn odd_trees_still_open() {
    let vpk = Vpk::from_bytes(one(b"caf\xe9", 0x7fff)).unwrap();
    assert_eq!(vpk.entries[0].path, "d/caf\u{e9}.txt");
    assert_eq!(vpk.read(&vpk.entries[0]).unwrap(), b"hi");
    let empty = b"\x34\x12\xaa\x55\x01\0\0\0\0\0\0\0".to_vec();
    assert!(Vpk::from_bytes(empty).unwrap().entries.is_empty());
}

#[test]
fn dir_suffix_matches_in_any_case() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("PAK01_DIR.VPK");
    std::fs::write(&dir, one(b"a", 0)).unwrap();
    std::fs::write(tmp.path().join("PAK01_000.VPK"), b"hi").unwrap();
    let vpk = Vpk::open(&dir).unwrap();
    assert_eq!(vpk.read(&vpk.entries[0]).unwrap(), b"hi");
    let single = tmp.path().join("single.vpk");
    std::fs::write(&single, one(b"a", 0)).unwrap();
    let vpk = Vpk::open(&single).unwrap();
    assert!(matches!(
        vpk.read(&vpk.entries[0]),
        Err(Error::NoArchive(_))
    ));
}

#[test]
fn repacking_into_the_source_skips_the_output() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    std::fs::create_dir_all(src.join("sub")).unwrap();
    std::fs::write(src.join("a.txt"), b"a").unwrap();
    // Same names in another folder are ordinary content.
    std::fs::write(src.join("sub/pak_dir.vpk"), b"keep").unwrap();
    std::fs::write(src.join("sub/pak_000.vpk"), b"keep").unwrap();
    let out = src.join("pak_dir.vpk");
    for chunk_size in [None, Some(1024), Some(1024)] {
        let opts = PackOptions {
            version: 2,
            chunk_size,
        };
        assert_eq!(pack(&src, &out, &opts).unwrap(), 3);
    }
}
