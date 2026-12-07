#[path = "support/images.rs"]
mod images;
mod support;

use images::photo;
use prybar_vtf::encode::{ENVMAP, NOMIP, NORMAL, ONEBITALPHA};
use prybar_vtf::{encode, set_flags, EncodeOptions, Error, OutFormat, Vtf};

#[test]
fn like_copies_version_format_flags_and_mips() {
    let flags = ONEBITALPHA | NOMIP | 0x4;
    let opts = EncodeOptions {
        minor: 2,
        flags,
        mips: Some(3),
        ..EncodeOptions::new(OutFormat::Dxt1)
    };
    let original = Vtf::parse(encode(&photo(64, 64), &opts).unwrap()).unwrap();
    let like = EncodeOptions::like(&original.header).unwrap();
    assert_eq!(like, opts);
    // A bigger reskin keeps every field but the size.
    let reskin = Vtf::parse(encode(&photo(256, 128), &like).unwrap())
        .unwrap()
        .header;
    let h = &original.header;
    assert_eq!(
        (reskin.minor, reskin.format_id, reskin.flags, reskin.mips),
        (h.minor, h.format_id, h.flags, h.mips)
    );
}

#[test]
fn like_maps_formats_and_refuses_layouts_it_cannot_write() {
    use OutFormat::{Bgr888, Bgra8888, Dxt1, Dxt5};
    let got = [0, 2, 14, 20, 5].map(OutFormat::closest);
    assert_eq!(got, [Bgra8888, Bgr888, Dxt5, Dxt1, Bgr888]);
    // A full chain stays a full chain at the new size.
    let full = Vtf::parse(encode(&photo(32, 32), &EncodeOptions::new(Dxt5)).unwrap()).unwrap();
    let like = EncodeOptions::like(&full.header).unwrap();
    let big = Vtf::parse(encode(&photo(128, 128), &like).unwrap()).unwrap();
    assert_eq!((like.mips, big.header.mips), (None, 8));
    let normal = Vtf::parse(support::vtf(5, 12, (4, 4), 1, &[0; 64])).unwrap();
    let mut header = normal.header.clone();
    header.flags = NORMAL;
    assert!(EncodeOptions::like(&header).unwrap().normal);
    for (frames, faces, depth, kind) in [
        (3, 1, 1, "animated"),
        (1, 6, 1, "cubemap"),
        (1, 1, 4, "volume"),
    ] {
        let mut h = normal.header.clone();
        (h.frames, h.faces, h.depth) = (frames, faces, depth);
        assert_eq!(EncodeOptions::like(&h), Err(Error::NotReencodable(kind)));
    }
}

#[test]
fn bad_input_is_an_error_with_the_nearest_sizes() {
    let opts = EncodeOptions::new(OutFormat::Dxt1);
    let err = encode(&photo(300, 64), &opts).unwrap_err();
    assert_eq!(
        err.to_string(),
        "texture size 300x64 is not a power of two (nearest: 256x64 or 512x64)"
    );
    let mut short = photo(4, 4);
    short.rgba.pop();
    assert_eq!(encode(&short, &opts), Err(Error::Pixels(63, 64)));
    assert_eq!(
        encode(
            &photo(4, 4),
            &EncodeOptions {
                minor: 1,
                ..opts.clone()
            }
        ),
        Err(Error::BadVersion(1))
    );
    assert!(matches!(
        encode(&photo(0, 4), &opts),
        Err(Error::Size(0, 4))
    ));
}

#[test]
fn set_flags_keeps_every_other_byte() {
    let file = encode(&photo(16, 16), &EncodeOptions::new(OutFormat::Dxt5)).unwrap();
    let edited = set_flags(&file, 0x8 | 0x2000).unwrap();
    assert_eq!(Vtf::parse(edited.clone()).unwrap().header.flags, 0x2008);
    let differ: Vec<usize> = (0..file.len()).filter(|&i| file[i] != edited[i]).collect();
    assert!(differ.iter().all(|i| (20..24).contains(i)));
    assert_eq!(set_flags(&file, ENVMAP), Err(Error::EnvmapFlag));
    assert_eq!(set_flags(b"nope", 0), Err(Error::BadMagic));
}
