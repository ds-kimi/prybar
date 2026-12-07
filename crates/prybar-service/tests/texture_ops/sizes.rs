use super::encode::template;
use super::picture;
use prybar_service::texture::{encode_file, load_image, nearest_pot, EncodeSettings, FormatChoice};
use prybar_service::ExitCode;
use prybar_vtf::Vtf;

#[test]
fn nearest_power_of_two() {
    let cases = [
        (1, 1),
        (3, 4),
        (5, 4),
        (6, 8),
        (12, 16),
        (300, 256),
        (384, 512),
        (8192, 8192),
    ];
    for (n, want) in cases {
        assert_eq!(nearest_pot(n), want, "{n}");
    }
}

#[test]
fn auto_and_lossless() {
    let tmp = tempfile::tempdir().unwrap();
    let png = tmp.path().join("a.png");
    picture().save(&png).unwrap();
    let out = tmp.path().join("a.vtf");
    let r = encode_file(&png, &out, None, &EncodeSettings::default(), false).unwrap();
    assert_eq!((r.format, r.version.as_str(), r.mips), ("DXT5", "7.4", 3));
    let lossless = EncodeSettings {
        format: Some(FormatChoice::Lossless),
        ..Default::default()
    };
    encode_file(&png, &out, None, &lossless, true).unwrap();
    let back = Vtf::parse(std::fs::read(&out).unwrap()).unwrap();
    let back = back.decode(0).unwrap();
    assert_eq!(
        back.rgba,
        load_image(&png).unwrap().rgba,
        "BGRA8888 is exact"
    );
}

#[test]
fn sizes_and_versions() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("a.vtf");
    // 6x3 is not a power of two: bad input naming the nearest sizes,
    // unless resized.
    let odd = tmp.path().join("odd.png");
    image::RgbaImage::new(6, 3).save(&odd).unwrap();
    let auto = EncodeSettings::default();
    let err = encode_file(&odd, &out, None, &auto, true).unwrap_err();
    assert_eq!(err.exit_code(), ExitCode::InvalidInput);
    assert!(err.to_string().contains("4x2 or 8x4"), "{err}");
    let resize = EncodeSettings {
        resize_pot: true,
        ..Default::default()
    };
    let r = encode_file(&odd, &out, None, &resize, true).unwrap();
    assert_eq!((r.width, r.height, r.resized_from), (8, 4, Some([6, 3])));
    let bad = EncodeSettings {
        version: Some(1),
        resize_pot: true,
        ..Default::default()
    };
    let err = encode_file(&odd, &out, None, &bad, true).unwrap_err();
    assert_eq!(err.exit_code(), ExitCode::Usage);
}

#[test]
fn template_kinds_that_cannot_be_reencoded_are_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let old = template(tmp.path());
    let mut bytes = std::fs::read(&old).unwrap();
    // Frame count lives at offset 24: two frames make it animated.
    bytes[24] = 2;
    std::fs::write(&old, bytes).unwrap();
    let png = tmp.path().join("a.png");
    picture().save(&png).unwrap();
    let out = tmp.path().join("a.vtf");
    let err = encode_file(&png, &out, Some(&old), &EncodeSettings::default(), false).unwrap_err();
    assert_eq!(err.exit_code(), ExitCode::InvalidInput);
    assert!(err.to_string().contains("animated"), "{err}");
    assert!(!out.exists());
}
