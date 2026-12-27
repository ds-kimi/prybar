//! Texture operations of the service: image input in every accepted
//! format, encoding with the "like" template, power-of-two handling and
//! flag edits by name.

mod encode;
mod flags;
mod hard;
mod sizes;

use prybar_service::texture::load_image;
use prybar_service::ExitCode;
use std::path::Path;

/// A 4x2 picture with one translucent pixel and distinct colours.
pub fn picture() -> image::RgbaImage {
    let mut img = image::RgbaImage::new(4, 2);
    for (x, y, p) in img.enumerate_pixels_mut() {
        *p = image::Rgba([x as u8 * 60, y as u8 * 200, 30, 255]);
    }
    img.put_pixel(3, 1, image::Rgba([10, 20, 30, 128]));
    img
}

#[test]
fn lossless_formats_read_exactly() {
    let tmp = tempfile::tempdir().unwrap();
    let img = picture();
    // PNG and TGA keep alpha and read back exactly.
    for ext in ["png", "tga"] {
        let path = tmp.path().join(format!("a.{ext}"));
        img.save(&path).unwrap();
        let got = load_image(&path).unwrap();
        assert_eq!((got.width, got.height), (4, 2), "{ext}");
        assert_eq!(got.rgba, img.as_raw().as_slice(), "{ext}");
    }
}

#[test]
fn lossy_formats_and_bad_files() {
    let tmp = tempfile::tempdir().unwrap();
    let img = picture();
    // BMP and JPEG drop or blur alpha: size and rough colour only.
    let opaque = image::DynamicImage::ImageRgba8(img.clone()).into_rgb8();
    for ext in ["bmp", "jpg"] {
        let path = tmp.path().join(format!("a.{ext}"));
        opaque.save(&path).unwrap();
        let got = load_image(&path).unwrap();
        assert_eq!((got.width, got.height), (4, 2), "{ext}");
        assert!(got.rgba.chunks(4).all(|p| p[3] == 255), "{ext}");
        let green = got.rgba[4 * 4 + 1];
        assert!(green > 150, "{ext}: second row is green, got {green}");
    }
    // A misleading extension is read by content; text is refused.
    let lying = tmp.path().join("b.jpg");
    img.save_with_format(&lying, image::ImageFormat::Png)
        .unwrap();
    assert_eq!(load_image(&lying).unwrap().rgba, img.as_raw().as_slice());
    let text = tmp.path().join("c.png");
    std::fs::write(&text, "not a picture").unwrap();
    let err = load_image(&text).unwrap_err();
    assert_eq!(err.exit_code(), ExitCode::InvalidInput, "{err}");
    let missing = load_image(Path::new("/no/such/file.png")).unwrap_err();
    assert_eq!(missing.exit_code(), ExitCode::Io);
}
