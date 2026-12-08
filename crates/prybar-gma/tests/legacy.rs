use prybar_gma::{workshop_bytes, Error};

fn lzma(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    lzma_rs::lzma_compress(&mut &data[..], &mut out).unwrap();
    out
}

#[test]
fn plain_gma_passes_through() {
    let gma = b"GMAD\x03rest".to_vec();
    assert_eq!(workshop_bytes(gma.clone(), 1 << 20).unwrap(), gma);
}

#[test]
fn legacy_bin_is_decompressed() {
    let gma = [b"GMAD\x03".as_slice(), &[7u8; 4096]].concat();
    assert_eq!(workshop_bytes(lzma(&gma), 1 << 20).unwrap(), gma);
}

#[test]
fn hostile_inputs_fail_cleanly() {
    let big = [b"GMAD".as_slice(), &[0u8; 8192]].concat();
    assert!(workshop_bytes(lzma(&big), 1024).is_err());
    assert!(matches!(
        workshop_bytes(lzma(b"not an addon"), 1 << 20),
        Err(Error::BadMagic)
    ));
    assert!(workshop_bytes(vec![0x5d, 0, 0, 1, 0, 0xff, 0xff], 1 << 20).is_err());
    assert!(workshop_bytes(Vec::new(), 1 << 20).is_err());
}
