use super::picture;
use prybar_service::texture::{encode_file, EncodeSettings, FormatChoice};
use prybar_service::ExitCode;
use prybar_vtf::{EncodeOptions, Header, OutFormat};
use std::path::Path;

fn header(path: &Path) -> Header {
    Header::parse(&std::fs::read(path).unwrap()).unwrap()
}

/// A 2x2 DXT5 7.3 template with clamp flags and a single mip.
pub fn template(dir: &Path) -> std::path::PathBuf {
    let img = prybar_vtf::Image {
        width: 2,
        height: 2,
        rgba: vec![255; 16],
    };
    let mut o = EncodeOptions::new(OutFormat::Dxt5);
    o.minor = 3;
    o.flags |= 0x4 | 0x8;
    o.mips = Some(1);
    let path = dir.join("old.vtf");
    std::fs::write(&path, prybar_vtf::encode(&img, &o).unwrap()).unwrap();
    path
}

#[test]
fn like_copies_the_template() {
    let tmp = tempfile::tempdir().unwrap();
    let old = template(tmp.path());
    let png = tmp.path().join("new.png");
    let big = image::imageops::resize(&picture(), 8, 4, image::imageops::FilterType::Nearest);
    big.save(&png).unwrap();
    let out = tmp.path().join("out/new.vtf");
    let r = encode_file(&png, &out, Some(&old), &EncodeSettings::default(), false).unwrap();
    let (h, t) = (header(&out), header(&old));
    let fields = |h: &Header| (h.minor, h.format_id, h.flags, h.mips);
    assert_eq!(fields(&h), fields(&t));
    assert_eq!((h.width, h.height), (8, 4), "a reskin may change size");
    assert_eq!((r.format, r.version.as_str(), r.mips), ("DXT5", "7.3", 1));
    assert!(
        r.flag_names.iter().any(|n| n == "clamp_s"),
        "{:?}",
        r.flag_names
    );
}

#[test]
fn overrides_win_over_the_template() {
    let tmp = tempfile::tempdir().unwrap();
    let old = template(tmp.path());
    let png = tmp.path().join("new.png");
    picture().save(&png).unwrap();
    let out = tmp.path().join("new.vtf");
    std::fs::write(&out, b"someone's file").unwrap();
    // An existing output needs overwrite; a format override swaps the
    // alpha flag and warns that DXT1 drops the translucent pixel.
    let s = EncodeSettings {
        format: Some(FormatChoice::Dxt1),
        version: Some(5),
        ..Default::default()
    };
    let err = encode_file(&png, &out, Some(&old), &s, false).unwrap_err();
    assert_eq!(err.exit_code(), ExitCode::Usage);
    let r = encode_file(&png, &out, Some(&old), &s, true).unwrap();
    let h = header(&out);
    let got = (h.format_id, h.minor, h.flags & 0x2000, h.flags & 0xc);
    assert_eq!(got, (13, 5, 0, 0xc));
    assert_eq!(r.notes.len(), 1, "{:?}", r.notes);
}
