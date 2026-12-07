//! Full size sweep, 1x1 to 4096x4096, every format. Slow in debug, so it
//! is ignored by default: `cargo test --release -p prybar-vtf --test
//! encode_sweep -- --ignored --nocapture`. With `PRYBAR_VTF_EVIDENCE`
//! set to a folder, the 1024 gradient and photo files are written there
//! for a look at banding and for the independent reader check.

#[path = "support/images.rs"]
mod images;

use images::{gradient, photo, psnr};
use prybar_vtf::{encode, EncodeOptions, Image, OutFormat, Vtf};

const FORMATS: [OutFormat; 4] = [
    OutFormat::Dxt1,
    OutFormat::Dxt5,
    OutFormat::Bgr888,
    OutFormat::Bgra8888,
];

#[test]
#[ignore = "slow: run in release"]
fn every_size_and_format_round_trips() {
    for side in (0..=12).map(|s| 1u32 << s) {
        for (name, img) in [
            ("gradient", gradient(side, side)),
            ("photo", photo(side, side)),
        ] {
            for format in FORMATS {
                let img = fit(&img, format);
                let file = encode(&img, &EncodeOptions::new(format)).unwrap();
                let back = Vtf::parse(file.clone()).unwrap().decode(0).unwrap();
                let (rgb, a) = (
                    psnr(&img.rgba, &back.rgba, [true, true, true, false]),
                    psnr(&img.rgba, &back.rgba, [false, false, false, true]),
                );
                println!("{name} {side} {format:?} rgb {rgb:.2} dB alpha {a:.2} dB");
                if matches!(format, OutFormat::Bgr888 | OutFormat::Bgra8888) {
                    assert_eq!(back, img, "{name} {side} {format:?}");
                }
                save(name, side, format, &file);
            }
        }
    }
}

/// Formats without alpha store opaque pixels; compare against that.
fn fit(img: &Image, format: OutFormat) -> Image {
    let opaque = matches!(format, OutFormat::Dxt1 | OutFormat::Bgr888);
    let rgba = img
        .rgba
        .chunks(4)
        .flat_map(|p| [p[0], p[1], p[2], if opaque { 255 } else { p[3] }])
        .collect();
    Image {
        rgba,
        ..img.clone()
    }
}

fn save(name: &str, side: u32, format: OutFormat, file: &[u8]) {
    let Some(dir) = std::env::var_os("PRYBAR_VTF_EVIDENCE") else {
        return;
    };
    if side == 1024 {
        let path = std::path::Path::new(&dir).join(format!("{name}_{format:?}.vtf").to_lowercase());
        std::fs::write(path, file).unwrap();
    }
}
