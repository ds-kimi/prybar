//! Images that are fine to pick but not what they seem.

use image::{ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};
use prybar_workshop::preview::{describe, prepare_preview};

/// The colour stored under clear pixels never shows in the JPEG.
#[test]
fn clear_pixels_do_not_show_their_hidden_colour() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("logo.png");
    let mut img = RgbaImage::from_pixel(600, 600, Rgba([255, 0, 255, 0]));
    for y in 0..600 {
        (300..600).for_each(|x| img.put_pixel(x, y, Rgba([200, 200, 200, 255])));
    }
    img.save(&path).unwrap();
    let sent = image::open(prepare_preview(&path, tmp.path()).unwrap()).unwrap();
    let sent = sent.to_rgb8();
    assert!(sent.get_pixel(100, 256).0.iter().all(|c| *c < 8));
    assert!(sent.get_pixel(400, 256).0.iter().all(|c| *c > 192));
}

/// A JPEG saved as `.png` uploads fine, so the previewer takes it too.
#[test]
fn a_wrong_extension_is_read_by_content() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("photo.png");
    let img = RgbImage::from_pixel(640, 480, Rgb([9, 9, 9]));
    img.save_with_format(&path, ImageFormat::Jpeg).unwrap();
    assert!(prepare_preview(&path, tmp.path()).is_ok());
    let info = describe(&path).unwrap();
    assert_eq!((info.width, info.height), (640, 480));
}

/// What the upload would refuse is said when the image is picked.
#[test]
fn a_side_too_long_is_a_problem() {
    let tmp = tempfile::tempdir().unwrap();
    let path = super::png(tmp.path(), 8193, 2);
    assert!(prepare_preview(&path, tmp.path()).is_err());
    assert!(describe(&path).unwrap().problem.is_some());
    let path = super::png(tmp.path(), 8192, 2);
    assert!(prepare_preview(&path, tmp.path()).is_ok());
    assert!(describe(&path).unwrap().problem.is_none());
}
