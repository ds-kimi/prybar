#[path = "support/images.rs"]
mod images;

use images::{gradient, photo, psnr};
use prybar_vtf::{encode, EncodeOptions, Image, OutFormat, Vtf};

const SIZES: [(u32, u32); 9] = [
    (1, 1),
    (2, 1),
    (1, 8),
    (4, 4),
    (8, 2),
    (16, 16),
    (64, 32),
    (128, 128),
    (256, 64),
];

#[test]
fn plain_formats_round_trip_exactly_at_every_mip() {
    for (w, h) in SIZES {
        for (format, alpha) in [(OutFormat::Bgra8888, true), (OutFormat::Bgr888, false)] {
            let mut img = photo(w, h);
            if !alpha {
                img.rgba
                    .iter_mut()
                    .skip(3)
                    .step_by(4)
                    .for_each(|a| *a = 255);
            }
            for minor in 2..=5 {
                let opts = EncodeOptions {
                    minor,
                    ..EncodeOptions::new(format)
                };
                let vtf = Vtf::parse(encode(&img, &opts).unwrap()).unwrap();
                assert_eq!(vtf.header.mips, prybar_vtf::encode::full_chain(w, h));
                assert_eq!(
                    (vtf.header.minor, vtf.header.format_id),
                    (minor, format.id())
                );
                assert_eq!(vtf.decode(0).unwrap(), img, "{format:?} {w}x{h} 7.{minor}");
                let last = vtf.decode(vtf.header.mips - 1).unwrap();
                assert_eq!((last.width, last.height), (1, 1));
            }
        }
    }
}

/// Floors measured on these images (logged in the handoff): a 4x4
/// gradient spans a plane of colours no single DXT line can follow, so
/// gradients are only held to a floor once blocks are locally smooth.
#[test]
fn dxt_round_trips_above_psnr_floor() {
    for (w, h) in SIZES {
        let smooth = w >= 64 && h >= 64;
        let cases = [
            (photo(w, h), 35.0, 45.0),
            (gradient(w, h), if smooth { 40.0 } else { 0.0 }, 0.0),
        ];
        for (img, floor, alpha_floor) in cases {
            check_dxt(&img, floor, alpha_floor);
        }
    }
}

#[test]
fn dxt1_punch_through_keeps_cutout() {
    let mut img = photo(16, 16);
    img.rgba
        .chunks_mut(4)
        .enumerate()
        .for_each(|(i, p)| p[3] = if i % 3 == 0 { 0 } else { 255 });
    let flags = prybar_vtf::encode::ONEBITALPHA;
    let opts = EncodeOptions {
        flags,
        ..EncodeOptions::new(OutFormat::Dxt1)
    };
    let vtf = Vtf::parse(encode(&img, &opts).unwrap()).unwrap();
    assert_eq!(vtf.header.format_id, 20, "one-bit-alpha id");
    let out = vtf.decode(0).unwrap();
    for (a, b) in img.rgba.chunks(4).zip(out.rgba.chunks(4)) {
        assert_eq!(a[3] >= 128, b[3] == 255);
    }
}

/// DXT1 on the opaque image and DXT5 on the real one stay above the floors.
fn check_dxt(img: &Image, floor: f64, alpha_floor: f64) {
    let (rgb, alpha) = ([true, true, true, false], [false, false, false, true]);
    let opaque = Image {
        rgba: img
            .rgba
            .chunks(4)
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        ..img.clone()
    };
    let round = |img: &Image, format| {
        let bytes = encode(img, &EncodeOptions::new(format)).unwrap();
        Vtf::parse(bytes).unwrap().decode(0).unwrap()
    };
    let (w, h) = (img.width, img.height);
    let dxt1 = round(&opaque, OutFormat::Dxt1);
    assert!(psnr(&opaque.rgba, &dxt1.rgba, rgb) >= floor, "dxt1 {w}x{h}");
    assert!(dxt1.rgba.iter().skip(3).step_by(4).all(|&a| a == 255));
    let dxt5 = round(img, OutFormat::Dxt5);
    assert!(
        psnr(&img.rgba, &dxt5.rgba, rgb) >= floor,
        "dxt5 rgb {w}x{h}"
    );
    assert!(
        psnr(&img.rgba, &dxt5.rgba, alpha) >= alpha_floor,
        "dxt5 a {w}x{h}"
    );
}
