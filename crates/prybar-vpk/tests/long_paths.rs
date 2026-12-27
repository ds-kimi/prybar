use prybar_io::Writer;
use prybar_vpk::{Error, Vpk};

/// The folder is stored once for all its files, so a long one repeated by
/// 20-byte records would turn a 1 MB file into gigabytes of paths.
#[test]
fn a_long_folder_cannot_be_multiplied_without_end() {
    let mut tree = Writer::new();
    tree.put_cstr("txt").put_cstr(&"d".repeat(4000));
    for _ in 0..40_000 {
        tree.put_cstr("a").put(0u32).put(0u16).put(0x7fffu16);
        tree.put(0u32).put(0u32).put(0xffffu16);
    }
    tree.put(0u8).put(0u8).put(0u8);
    let tree = tree.into_inner();
    let mut w = Writer::new();
    w.put(0x55aa_1234u32).put(1u32).put(tree.len() as u32);
    w.put_bytes(&tree);
    assert!(matches!(
        Vpk::from_bytes(w.into_inner()),
        Err(Error::Format(_))
    ));
}
